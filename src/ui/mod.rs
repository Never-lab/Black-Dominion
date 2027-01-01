//! UI zone: minimal egui HUD, dialogue box and district tint for the M2 slice.
//!
//! It only reads the campaign and calls its actions; no game rules here. Every colour
//! is a PLACEHOLDER: the repo has no graphic assets yet (docs/asset-register.md).

use std::path::Path;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};

use crate::campaign::{Campaign, Refusal, Status, DATA_DIR};
use crate::economy::BusinessKind;
use crate::encounters::Action;
use crate::render::map::world_to_tile;
use crate::render::{MapHalfExtent, MapSource, MapTile};
use crate::world::{contains_tile, Controller};

const START_ZOOM: f32 = 0.8;
const LOG_LINES: usize = 6;
const TYPE_CHARS_PER_S: f32 = 45.0;

/// How long the current dialogue line has been on screen.
#[derive(Resource, Default)]
struct Typewriter {
    node: String,
    elapsed: f32,
}

/// The part of `text` already typed after `elapsed` seconds.
fn typed(text: &str, elapsed: f32) -> &str {
    let shown = (elapsed * TYPE_CHARS_PER_S) as usize;
    text.char_indices()
        .nth(shown)
        .map_or(text, |(end, _)| &text[..end])
}

/// The running campaign plus what the HUD needs to remember.
#[derive(Resource)]
pub struct Game {
    pub campaign: Campaign,
    pub selected: usize,
    /// Why the last action was refused, empty if it went through.
    pub notice: String,
}

/// A button press, applied after drawing so the panels can borrow the campaign freely.
enum Command {
    Select(usize),
    Open(usize, BusinessKind),
    Reinforce(usize),
    Recruit,
    Attack(usize),
    Challenge(usize),
    Choose(usize),
    Act(Action),
    EndWeek,
    Restart,
}

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default())
            .init_resource::<Typewriter>()
            .insert_resource(MapSource(Path::new(DATA_DIR).join("city.ron")))
            .add_systems(Startup, start_game)
            .add_systems(PostStartup, zoom_in)
            .add_systems(Update, (pick_district, tint_map).chain())
            .add_systems(EguiPrimaryContextPass, draw_hud);
    }
}

fn load_game() -> Option<Game> {
    match Campaign::load(Path::new(DATA_DIR)) {
        Ok(campaign) => {
            // Start on the first district the player owns.
            let selected = campaign
                .sites
                .iter()
                .position(|s| s.state.controller == Controller::Player)
                .unwrap_or(0);
            Some(Game {
                campaign,
                selected,
                notice: String::new(),
            })
        }
        Err(e) => {
            error!("campaign not loaded: {e}");
            None
        }
    }
}

fn start_game(mut commands: Commands) {
    if let Some(game) = load_game() {
        commands.insert_resource(game);
    }
}

fn zoom_in(mut camera: Query<&mut Projection, With<Camera2d>>) {
    for mut projection in &mut camera {
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scale = START_ZOOM;
        }
    }
}

/// PLACEHOLDER colour of whoever controls a district.
fn owner_rgb(controller: &Controller) -> [u8; 3] {
    match controller {
        Controller::Nobody => [95, 95, 95],
        Controller::Player => [55, 140, 75],
        Controller::Gang(id) if id == "faro" => [55, 90, 165],
        Controller::Gang(_) => [160, 55, 55],
    }
}

fn swatch(controller: &Controller) -> egui::Color32 {
    let [r, g, b] = owner_rgb(controller);
    egui::Color32::from_rgb(r, g, b)
}

fn tint_map(game: Option<Res<Game>>, mut tiles: Query<(&MapTile, &mut Sprite)>) {
    let Some(game) = game.filter(|g| g.is_changed()) else {
        return;
    };
    for (tile, mut sprite) in &mut tiles {
        let Some(site) = game.campaign.sites.get(tile.district) else {
            continue;
        };
        let light = match (tile.district == game.selected, tile.border) {
            (true, true) => 1.8,
            (true, false) => 1.25,
            (false, true) => 0.55,
            (false, false) => 1.0,
        };
        let [r, g, b] = owner_rgb(&site.state.controller).map(|c| f32::from(c) / 255.0 * light);
        sprite.color = Color::srgb(r.min(1.0), g.min(1.0), b.min(1.0));
    }
}

/// Left click on the map selects a district.
fn pick_district(
    game: Option<ResMut<Game>>,
    mouse: Res<ButtonInput<MouseButton>>,
    egui: Res<EguiWantsInput>,
    half: Res<MapHalfExtent>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
) {
    let Some(mut game) = game else { return };
    if !mouse.just_pressed(MouseButton::Left) || egui.wants_any_pointer_input() {
        return;
    }
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(pos) = camera.viewport_to_world_2d(transform, cursor) else {
        return;
    };
    let tile = world_to_tile(pos, half.0);
    let hit = game
        .campaign
        .sites
        .iter()
        .position(|s| contains_tile(&s.district.polygon, tile));
    if let Some(site) = hit {
        game.selected = site;
        game.notice.clear();
    }
}

fn draw_hud(
    mut contexts: EguiContexts,
    game: Option<ResMut<Game>>,
    time: Res<Time>,
    mut typewriter: ResMut<Typewriter>,
) -> Result {
    let Some(mut game) = game else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let mut command = None;
    status_window(ctx, &game, &mut command);
    district_window(ctx, &game, &mut command);
    log_window(ctx, &game);
    let node = game.campaign.current_node().map_or("", |n| n.id.as_str());
    if typewriter.node != node {
        typewriter.node = node.to_string();
        typewriter.elapsed = 0.0;
    } else {
        typewriter.elapsed += time.delta_secs();
    }
    if game.campaign.encounter.is_some() {
        dialogue_window(ctx, &game.campaign, &mut typewriter.elapsed, &mut command);
    }
    if let Some(command) = command {
        apply(&mut game, command);
    }
    Ok(())
}

fn apply(game: &mut Game, command: Command) {
    let c = &mut game.campaign;
    let result: Result<(), Refusal> = match command {
        Command::Select(site) => {
            game.selected = site;
            Ok(())
        }
        Command::Open(site, kind) => c.open_business(site, kind),
        Command::Reinforce(site) => c.reinforce(site),
        Command::Recruit => c.recruit(),
        Command::Attack(site) => c.attack(site),
        Command::Challenge(site) => c.challenge_boss(site),
        Command::Choose(index) => c.choose(index),
        Command::Act(action) => c.act(action),
        Command::EndWeek => c.end_week(),
        Command::Restart => {
            if let Some(fresh) = load_game() {
                *game = fresh;
            }
            Ok(())
        }
    };
    game.notice = result.err().map(|e| e.to_string()).unwrap_or_default();
}

fn status_window(ctx: &egui::Context, game: &Game, command: &mut Option<Command>) {
    let c = &game.campaign;
    egui::Window::new("Black Dominion")
        .anchor(egui::Align2::LEFT_TOP, [8.0, 8.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(format!("Settimana {}", c.week));
            ui.label(format!("Denaro pulito: {}", c.cash));
            ui.label(format!("Denaro sporco: {}", c.dirty));
            ui.label(format!("Uomini liberi: {}", c.men));
            ui.label(format!("Rispetto: {}", c.respect));
            ui.label(format!("Heat: {}/100", c.heat));
            for gang in &c.gangs {
                let colour = swatch(&Controller::Gang(gang.id.clone()));
                ui.colored_label(colour, format!("{}: {}", gang.name, gang.relation));
            }
            ui.separator();
            if ui.button("Chiudi la settimana").clicked() {
                *command = Some(Command::EndWeek);
            }
            if ui
                .button(format!("Recluta un uomo ({})", c.rules.recruit_cost))
                .clicked()
            {
                *command = Some(Command::Recruit);
            }
            if c.status() != Status::Playing {
                ui.heading(if c.status() == Status::Won {
                    "Hai preso la città."
                } else {
                    "Hai perso l'ultimo quartiere."
                });
                if ui.button("Ricomincia").clicked() {
                    *command = Some(Command::Restart);
                }
            }
        });
}

fn district_window(ctx: &egui::Context, game: &Game, command: &mut Option<Command>) {
    let c = &game.campaign;
    egui::Window::new("Quartieri")
        .anchor(egui::Align2::RIGHT_TOP, [-8.0, 8.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_max_width(240.0);
            for (i, site) in c.sites.iter().enumerate() {
                let label = egui::RichText::new(&site.district.name)
                    .color(swatch(&site.state.controller))
                    .strong();
                if ui.selectable_label(i == game.selected, label).clicked() {
                    *command = Some(Command::Select(i));
                }
            }
            ui.separator();
            let i = game.selected;
            let Some(site) = c.sites.get(i) else { return };
            let owner = match &site.state.controller {
                Controller::Nobody => "nessuno",
                Controller::Player => "tu",
                Controller::Gang(id) => c.gang(id).map_or("?", |g| g.name.as_str()),
            };
            ui.label(format!("Controllo: {owner}"));
            ui.label(format!(
                "Valore {} · Difesa {}",
                site.state.value, site.state.defense
            ));
            if let Some(def) = site.business.and_then(|k| c.business(k)) {
                ui.label(format!("Business: {}", def.name));
            }
            match &site.state.controller {
                Controller::Gang(id) => {
                    if *id == c.boss.gang && !c.boss_defeated {
                        if ui.button(format!("Affronta {}", c.boss.name)).clicked() {
                            *command = Some(Command::Challenge(i));
                        }
                    } else if ui.button("Assalta").clicked() {
                        *command = Some(Command::Attack(i));
                    }
                }
                _ => {
                    if site.business.is_none() {
                        for def in &c.businesses {
                            let text = format!(
                                "{}: {} € · {} uomini · heat +{}",
                                def.name, def.setup_cost, def.men, def.heat
                            );
                            if ui.button(text).clicked() {
                                *command = Some(Command::Open(i, def.kind));
                            }
                        }
                    }
                    if site.state.controller == Controller::Player
                        && ui.button("Rinforza (1 uomo)").clicked()
                    {
                        *command = Some(Command::Reinforce(i));
                    }
                }
            }
            if !game.notice.is_empty() {
                ui.colored_label(egui::Color32::YELLOW, &game.notice);
            }
        });
}

fn log_window(ctx: &egui::Context, game: &Game) {
    egui::Window::new("Cronaca")
        .anchor(egui::Align2::LEFT_BOTTOM, [8.0, -8.0])
        .resizable(false)
        .show(ctx, |ui| {
            let log = &game.campaign.log;
            for line in &log[log.len().saturating_sub(LOG_LINES)..] {
                ui.label(line);
            }
        });
}

fn dialogue_window(
    ctx: &egui::Context,
    c: &Campaign,
    elapsed: &mut f32,
    command: &mut Option<Command>,
) {
    egui::Window::new("Scontro")
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_width(520.0);
            ui.horizontal(|ui| {
                // PLACEHOLDER portrait: a flat square until an ArtCraft asset exists.
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, 4.0, egui::Color32::from_rgb(160, 55, 55));
                ui.vertical(|ui| {
                    ui.strong(&c.boss.name);
                    ui.small("ritratto PLACEHOLDER");
                });
            });
            if let Some(node) = c.current_node() {
                let shown = typed(&node.text, *elapsed);
                let line = ui.add(egui::Label::new(shown).sense(egui::Sense::click()));
                if shown.len() < node.text.len() {
                    // A click on the line shows it all; answers appear once it is complete.
                    if line.clicked() {
                        *elapsed = f32::MAX;
                    }
                    ui.small("clic sul testo per mostrarlo tutto");
                } else {
                    for (i, choice) in node.choices.iter().enumerate() {
                        if ui.button(&choice.text).clicked() {
                            *command = Some(Command::Choose(i));
                        }
                    }
                }
            } else {
                ui.label("Come la risolvi?");
                let price = c.boss.price(c.attitude());
                for (label, action) in [
                    (
                        format!("Intimidisci (rispetto > {})", c.boss.strength),
                        Action::Intimidate,
                    ),
                    (format!("Corrompi ({price} €)"), Action::Bribe),
                    (
                        format!("Combatti (servono {} uomini)", c.boss.strength),
                        Action::Fight,
                    ),
                ] {
                    if ui.button(label).clicked() {
                        *command = Some(Command::Act(action));
                    }
                }
            }
            if ui.button("Ritirata (costa rispetto)").clicked() {
                *command = Some(Command::Act(Action::Retreat));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typewriter_reveals_whole_characters_and_ends_with_the_full_text() {
        let text = "Città è qui";
        assert_eq!(typed(text, 0.0), "");
        assert_eq!(typed(text, 5.5 / TYPE_CHARS_PER_S), "Città");
        assert_eq!(typed(text, f32::MAX), text);
    }
}
