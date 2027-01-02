//! Campaign: the game loop that ties world, economy, factions, encounters and dialogue.
//!
//! Pure rules, no Bevy. Every action is a method; player-facing messages go to `log`.

use std::{fmt, path::Path};

use serde::Deserialize;

use crate::dialogue::{Attitude, Dialogue, Node};
use crate::economy::{self, BusinessDef, BusinessKind, Funds, HeatRules, Rng};
use crate::encounters::{self, Action, Battle, Boss, BossFile, Ctx, Forces, Outcome, Stage};
use crate::factions::{self, FactionRules, Gang, Reaction};
use crate::world::{
    adjacency, parse_districts, transfer_control, ControlChange, Controller, District,
    DistrictState,
};

/// Folder of the M2 data, relative to the working directory (run from the repo root).
pub const DATA_DIR: &str = "assets/data/m2";

/// Encounter rules and one file per boss, next to the M2 data folder.
const BOSS_DIR: &str = "../m5";
const BOSS_FILES: [&str; 2] = ["vanni.ron", "ferrante.ron"];

const RESPECT_PER_BUSINESS: u32 = 2;
const RESPECT_PER_CONQUEST: u32 = 5;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct StartingPlayer {
    pub cash: u32,
    pub respect: u32,
    pub men: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Rules {
    pub recruit_cost: u32,
    pub raid_heat: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct DistrictSetup {
    id: String,
    controller: Controller,
    value: u32,
    defense: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct Scenario {
    player: StartingPlayer,
    seed: u64,
    rules: Rules,
    heat: HeatRules,
    businesses: Vec<BusinessDef>,
    gangs: Vec<Gang>,
    districts: Vec<DistrictSetup>,
}

#[derive(Debug, Clone)]
pub struct Site {
    pub district: District,
    pub state: DistrictState,
    pub business: Option<BusinessKind>,
}

/// A running boss encounter: first the conversation, then one action per turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encounter {
    pub site: usize,
    /// Index into `Campaign::foes`.
    pub foe: usize,
    /// Current dialogue node; `None` once the talking is over.
    pub node: Option<String>,
    pub battle: Battle,
}

/// A boss in the city, with the dialogue of the encounter.
#[derive(Debug, Clone)]
pub struct Foe {
    pub boss: Boss,
    pub defeated: bool,
    pub(crate) dialogue: Dialogue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

/// Why an action was refused. `Display` is the message shown to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    GameOver,
    InEncounter,
    NoEncounter,
    NotYours,
    NotReachable,
    Occupied,
    NoCash,
    NoMen,
    NoRespect,
    NotEnemy,
    BossGuarded,
    NotBossTurf,
    StillTalking,
    BadChoice,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::GameOver => "La partita è finita.",
            Refusal::InEncounter => "Prima chiudi lo scontro in corso.",
            Refusal::NoEncounter => "Nessuno scontro in corso.",
            Refusal::NotYours => "Il quartiere non è tuo.",
            Refusal::NotReachable => "Il quartiere non confina con il tuo territorio.",
            Refusal::Occupied => "C'è già un business in questo quartiere.",
            Refusal::NoCash => "Non hai abbastanza denaro.",
            Refusal::NoMen => "Non hai abbastanza uomini liberi.",
            Refusal::NoRespect => "Non hai abbastanza rispetto.",
            Refusal::NotEnemy => "Non è il quartiere di una gang rivale.",
            Refusal::BossGuarded => "Il boss protegge il quartiere: devi affrontarlo.",
            Refusal::NotBossTurf => "Qui non c'è nessun boss da affrontare.",
            Refusal::StillTalking => "Il dialogo non è finito.",
            Refusal::BadChoice => "Scelta non valida.",
        })
    }
}

#[derive(Debug, Clone)]
pub struct Campaign {
    pub sites: Vec<Site>,
    neighbours: Vec<Vec<usize>>,
    pub gangs: Vec<Gang>,
    pub foes: Vec<Foe>,
    pub encounter_rules: encounters::Rules,
    pub businesses: Vec<BusinessDef>,
    pub rules: Rules,
    pub heat_rules: HeatRules,
    pub(crate) rng: Rng,
    pub faction_rules: FactionRules,
    pub week: u32,
    /// Clean money.
    pub cash: u32,
    /// Money from the businesses, usable only after laundering.
    pub dirty: u32,
    pub respect: u32,
    pub heat: u32,
    /// Free men, not garrisoned anywhere.
    pub men: u32,
    pub encounter: Option<Encounter>,
    pub log: Vec<String>,
}

impl Campaign {
    /// Loads city and scenario from `dir`, and the boss data from its `m5` sibling.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name)).map_err(|e| format!("cannot read {name}: {e}"))
        };
        let bosses = BOSS_FILES
            .iter()
            .map(|f| read(&format!("{BOSS_DIR}/{f}")))
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_ron(
            &read("city.ron")?,
            &read("scenario.ron")?,
            &bosses.iter().map(String::as_str).collect::<Vec<_>>(),
            &read(&format!("{BOSS_DIR}/encounter.ron"))?,
            &read("factions.ron")?,
        )
    }

    pub fn from_ron(
        city: &str,
        scenario: &str,
        boss_files: &[&str],
        encounter_rules_src: &str,
        faction_rules_src: &str,
    ) -> Result<Self, String> {
        let faction_rules = factions::parse_rules(faction_rules_src)?;
        let districts = parse_districts(city).map_err(|e| e.to_string())?;
        let s: Scenario =
            ron::from_str(scenario).map_err(|e| format!("scenario parse error: {e}"))?;
        if s.districts.len() != districts.len() {
            return Err("scenario and city list different districts".into());
        }
        let mut foes: Vec<Foe> = Vec::new();
        for src in boss_files {
            let file = BossFile::parse(src)?;
            let gang = &file.boss.gang;
            if !s.gangs.iter().any(|g| &g.id == gang) {
                return Err(format!("boss gang not found: {gang}"));
            }
            if foes.iter().any(|f| &f.boss.gang == gang) {
                return Err(format!("two bosses for one gang: {gang}"));
            }
            foes.push(Foe {
                boss: file.boss,
                defeated: false,
                dialogue: file.dialogue,
            });
        }
        let neighbours = adjacency(&districts);
        let mut sites = Vec::new();
        for district in districts {
            let setup = s
                .districts
                .iter()
                .find(|d| d.id == district.id)
                .ok_or_else(|| format!("district missing from scenario: {}", district.id))?;
            if let Controller::Gang(id) = &setup.controller {
                if !s.gangs.iter().any(|g| &g.id == id) {
                    return Err(format!("unknown gang: {id}"));
                }
            }
            sites.push(Site {
                district,
                state: DistrictState {
                    controller: setup.controller.clone(),
                    value: setup.value,
                    defense: setup.defense,
                },
                business: None,
            });
        }
        Ok(Campaign {
            sites,
            neighbours,
            gangs: s.gangs,
            foes,
            encounter_rules: encounters::Rules::parse(encounter_rules_src)?,
            businesses: s.businesses,
            rules: s.rules,
            heat_rules: s.heat,
            rng: Rng::new(s.seed),
            faction_rules,
            week: 1,
            cash: s.player.cash,
            dirty: 0,
            respect: s.player.respect,
            heat: 0,
            men: s.player.men,
            encounter: None,
            log: Vec::new(),
        })
    }

    pub fn status(&self) -> Status {
        let mine = self
            .sites
            .iter()
            .filter(|s| s.state.controller == Controller::Player)
            .count();
        if mine == 0 {
            Status::Lost
        } else if mine == self.sites.len() {
            Status::Won
        } else {
            Status::Playing
        }
    }

    pub fn gang(&self, id: &str) -> Option<&Gang> {
        self.gangs.iter().find(|g| g.id == id)
    }

    pub fn business(&self, kind: BusinessKind) -> Option<&BusinessDef> {
        self.businesses.iter().find(|b| b.kind == kind)
    }

    /// Whether `site` is the player's or borders a player district.
    pub fn reachable(&self, site: usize) -> bool {
        let mine = |i: usize| self.sites[i].state.controller == Controller::Player;
        mine(site) || self.neighbours[site].iter().any(|&n| mine(n))
    }

    fn attitude_of(&self, foe: usize) -> Attitude {
        let gang = &self.foes[foe].boss.gang;
        Attitude::from_relation(self.gang(gang).map_or(0, |g| g.relation))
    }

    /// Attitude of the boss of the running encounter, neutral outside one.
    pub fn attitude(&self) -> Attitude {
        self.encounter
            .as_ref()
            .map_or(Attitude::Neutral, |e| self.attitude_of(e.foe))
    }

    pub(crate) fn foe_of(&self, gang: &str) -> Option<usize> {
        self.foes.iter().position(|f| f.boss.gang == gang)
    }

    /// The undefeated boss who protects `site`, if any.
    pub fn guardian(&self, site: usize) -> Option<&Boss> {
        let Controller::Gang(id) = &self.sites.get(site)?.state.controller else {
            return None;
        };
        let foe = &self.foes[self.foe_of(id)?];
        (!foe.defeated).then_some(&foe.boss)
    }

    /// Boss of the running encounter.
    pub fn opponent(&self) -> Option<&Boss> {
        Some(&self.foes[self.encounter.as_ref()?.foe].boss)
    }

    fn ready(&self) -> Result<(), Refusal> {
        if self.status() != Status::Playing {
            Err(Refusal::GameOver)
        } else if self.encounter.is_some() {
            Err(Refusal::InEncounter)
        } else {
            Ok(())
        }
    }

    fn take(&mut self, site: usize, to: Controller) {
        // `to` is never `Nobody` here, so the transfer cannot fail.
        if let Ok(state) = transfer_control(&self.sites[site].state, to, ControlChange::Conquest) {
            self.sites[site].state = state;
        }
    }

    /// Opens a business. A free neighbouring district becomes the player's; rivals react.
    pub fn open_business(&mut self, site: usize, kind: BusinessKind) -> Result<(), Refusal> {
        self.ready()?;
        if matches!(self.sites[site].state.controller, Controller::Gang(_)) {
            return Err(Refusal::NotYours);
        }
        if !self.reachable(site) {
            return Err(Refusal::NotReachable);
        }
        if self.sites[site].business.is_some() {
            return Err(Refusal::Occupied);
        }
        let def = self.business(kind).ok_or(Refusal::BadChoice)?.clone();
        if self.respect < def.min_respect {
            return Err(Refusal::NoRespect);
        }
        if self.cash < def.setup_cost {
            return Err(Refusal::NoCash);
        }
        if self.men < def.men {
            return Err(Refusal::NoMen);
        }
        self.cash -= def.setup_cost;
        self.men -= def.men;
        self.respect += RESPECT_PER_BUSINESS;
        self.take(site, Controller::Player);
        self.sites[site].state.defense += def.men;
        self.sites[site].business = Some(kind);
        self.log.push(format!(
            "Aperto: {} a {}.",
            def.name, self.sites[site].district.name
        ));
        self.rivals_react(site, def.risk);
        Ok(())
    }

    /// Every gang holding a district next to `site` reacts once.
    fn rivals_react(&mut self, site: usize, risk: u32) {
        for g in 0..self.gangs.len() {
            if self.sites[site].state.controller != Controller::Player {
                return;
            }
            let turf = Controller::Gang(self.gangs[g].id.clone());
            let next_to: Vec<usize> = self.neighbours[site]
                .iter()
                .copied()
                .filter(|&n| self.sites[n].state.controller == turf)
                .collect();
            if next_to.is_empty() {
                continue;
            }
            let reaction = factions::react(
                &self.gangs[g],
                self.sites[site].state.defense,
                &self.faction_rules,
            );
            let gang = self.gangs[g].name.clone();
            let place = self.sites[site].district.name.clone();
            match reaction {
                Reaction::Attack => {
                    self.take(site, turf);
                    self.sites[site].business = None;
                    self.gangs[g].change_relation(-20);
                    self.log
                        .push(format!("{gang} attacca e si prende {place}."));
                }
                Reaction::Raid => {
                    self.cash = self.cash.saturating_sub(risk);
                    self.heat = (self.heat + self.rules.raid_heat).min(economy::MAX_HEAT);
                    self.gangs[g].change_relation(-10);
                    self.log.push(format!("{gang} fa irruzione a {place}."));
                }
                Reaction::Fortify => {
                    for n in next_to {
                        self.sites[n].state.defense += 1;
                    }
                    self.gangs[g].change_relation(-5);
                    self.log
                        .push(format!("{gang} rafforza i confini vicino a {place}."));
                }
            }
        }
    }

    /// Moves one free man into a player district.
    pub fn reinforce(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        if self.sites[site].state.controller != Controller::Player {
            return Err(Refusal::NotYours);
        }
        self.men = self.men.checked_sub(1).ok_or(Refusal::NoMen)?;
        self.sites[site].state.defense += 1;
        Ok(())
    }

    pub fn recruit(&mut self) -> Result<(), Refusal> {
        self.ready()?;
        self.cash = self
            .cash
            .checked_sub(self.rules.recruit_cost)
            .ok_or(Refusal::NoCash)?;
        self.men += 1;
        Ok(())
    }

    /// Territory of a gang that the player can move against.
    fn enemy(&self, site: usize) -> Result<String, Refusal> {
        let Controller::Gang(id) = &self.sites[site].state.controller else {
            return Err(Refusal::NotEnemy);
        };
        if !self.reachable(site) {
            return Err(Refusal::NotReachable);
        }
        Ok(id.clone())
    }

    /// Open assault on a gang district without a boss in the way.
    pub fn attack(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        let id = self.enemy(site)?;
        if self.guardian(site).is_some() {
            return Err(Refusal::BossGuarded);
        }
        if self.men == 0 {
            return Err(Refusal::NoMen);
        }
        let defense = self.sites[site].state.defense;
        let place = self.sites[site].district.name.clone();
        if self.men > defense {
            self.men -= defense / 2;
            self.take(site, Controller::Player);
            self.respect += RESPECT_PER_CONQUEST;
            if let Some(g) = self.gangs.iter_mut().find(|g| g.id == id) {
                g.strength = g.strength.saturating_sub(1);
                g.change_relation(-30);
            }
            self.log.push(format!("Hai conquistato {place}."));
        } else {
            self.men -= 1;
            self.respect = self.respect.saturating_sub(2);
            self.log.push(format!("Assalto a {place} respinto."));
        }
        Ok(())
    }

    /// Starts the encounter with the boss who guards `site`.
    pub fn challenge_boss(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        let gang = self.enemy(site)?;
        let foe = self
            .foe_of(&gang)
            .filter(|&f| !self.foes[f].defeated)
            .ok_or(Refusal::NotBossTurf)?;
        let dialogue = &self.foes[foe].dialogue;
        let node = dialogue.entry(self.attitude_of(foe)).to_string();
        self.encounter = Some(Encounter {
            site,
            foe,
            node: Some(node),
            battle: Battle::new(&self.encounter_rules),
        });
        Ok(())
    }

    /// Dialogue node the player is answering, if the conversation is still going.
    pub fn current_node(&self) -> Option<&Node> {
        let e = self.encounter.as_ref()?;
        self.foes[e.foe].dialogue.node(e.node.as_deref()?)
    }

    /// Answers the current node; the answer moves the relationship with the boss gang.
    pub fn choose(&mut self, index: usize) -> Result<(), Refusal> {
        let choice = self
            .current_node()
            .ok_or(Refusal::NoEncounter)?
            .choices
            .get(index)
            .ok_or(Refusal::BadChoice)?
            .clone();
        let gang = self.opponent().ok_or(Refusal::NoEncounter)?.gang.clone();
        if let Some(g) = self.gangs.iter_mut().find(|g| g.id == gang) {
            g.change_relation(choice.relation);
        }
        if let Some(e) = self.encounter.as_mut() {
            e.node = choice.next;
            if e.node.is_none() && e.battle.stage == Stage::Talking {
                e.battle.finish_talk().map_err(|_| Refusal::NoEncounter)?;
            }
        }
        Ok(())
    }

    /// Plays one turn. Retreat works at any moment, the rest only after the talk.
    pub fn act(&mut self, action: Action) -> Result<(), Refusal> {
        let mut encounter = self.encounter.clone().ok_or(Refusal::NoEncounter)?;
        if action != Action::Retreat && encounter.node.is_some() {
            return Err(Refusal::StillTalking);
        }
        let site = encounter.site;
        let foe = encounter.foe;
        let attitude = self.attitude_of(foe);
        let roll = self.rng.below(100) as u32;
        let turn = encounter
            .battle
            .act(
                action,
                Ctx {
                    forces: Forces {
                        respect: self.respect,
                        cash: self.cash,
                        men: self.men,
                    },
                    boss: &self.foes[foe].boss,
                    attitude,
                    rules: &self.encounter_rules,
                    roll,
                },
            )
            .map_err(|e| match (e, action) {
                (encounters::EncounterError::CannotAfford, Action::Bribe) => Refusal::NoCash,
                (encounters::EncounterError::CannotAfford, Action::Fight) => Refusal::NoMen,
                (encounters::EncounterError::CannotAfford, _) => Refusal::NoRespect,
                (encounters::EncounterError::WrongStage, _) => Refusal::NoEncounter,
            })?;
        self.cash = self.cash.saturating_sub(turn.effects.cash_spent);
        self.men = self.men.saturating_sub(turn.effects.men_lost);
        self.respect = self.respect.saturating_sub(turn.effects.respect_lost);

        let place = self.sites[site].district.name.clone();
        let boss = self.foes[foe].boss.name.clone();
        let Some(outcome) = encounter.battle.outcome() else {
            self.log.push(format!(
                "{boss} non cede: turno {} di {}.",
                encounter.battle.turn, encounter.battle.max_turns
            ));
            self.encounter = Some(encounter);
            return Ok(());
        };
        self.encounter = None;
        match outcome {
            Outcome::Defeated => {
                self.foes[foe].defeated = true;
                self.take(site, Controller::Player);
                self.respect += RESPECT_PER_CONQUEST;
                self.log.push(format!("{boss} cede: {place} ora è tuo."));
            }
            Outcome::Held => self.log.push(format!("{boss} tiene {place}.")),
            Outcome::Retreated => self.log.push(format!("Ti ritiri da {place}.")),
        }
        Ok(())
    }

    /// Runs the weekly economy: rent, raids, laundering, upkeep, heat and police actions.
    pub fn end_week(&mut self) -> Result<(), Refusal> {
        self.ready()?;
        let open_sites: Vec<(usize, BusinessDef)> = self
            .sites
            .iter()
            .enumerate()
            .filter_map(|(i, s)| Some((i, self.business(s.business?)?.clone())))
            .collect();
        let open: Vec<(&BusinessDef, u32)> = open_sites
            .iter()
            .map(|(i, def)| (def, self.sites[*i].state.value))
            .collect();
        let funds = Funds {
            clean: self.cash,
            dirty: self.dirty,
        };
        let report = economy::settle_week(&open, funds, self.heat, &self.heat_rules, &mut self.rng);
        self.cash = report.funds.clean;
        self.dirty = report.funds.dirty;
        self.heat = report.heat;
        self.log.push(format!(
            "Settimana {}: incassi sporchi {}, lavati {} (commissione {}), costi {}, heat {}.",
            self.week, report.rent, report.washed, report.commission, report.upkeep, report.heat
        ));
        if report.raids > 0 {
            self.log
                .push(format!("Retate della polizia: {}.", report.raids));
        }
        if let Some(k) = report.seized {
            let (site, def) = &open_sites[k];
            self.sites[*site].business = None;
            self.log.push(format!(
                "La polizia chiude {} a {}.",
                def.name, self.sites[*site].district.name
            ));
        }
        if report.district_at_risk {
            self.lose_random_district();
        }
        self.week += 1;
        Ok(())
    }

    /// The local boss is arrested: one player district goes back to nobody.
    fn lose_random_district(&mut self) {
        let mine: Vec<usize> = (0..self.sites.len())
            .filter(|&i| self.sites[i].state.controller == Controller::Player)
            .collect();
        if mine.is_empty() {
            return;
        }
        let site = mine[self.rng.below(mine.len())];
        if let Ok(state) = transfer_control(
            &self.sites[site].state,
            Controller::Nobody,
            ControlChange::Abandonment,
        ) {
            self.sites[site].state = state;
            self.sites[site].business = None;
            self.log.push(format!(
                "Il tuo referente è stato arrestato: perdi {}.",
                self.sites[site].district.name
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CITY: &str = include_str!("../../assets/data/m2/city.ron");
    const SCENARIO: &str = include_str!("../../assets/data/m2/scenario.ron");
    const VANNI: &str = include_str!("../../assets/data/m5/vanni.ron");
    const FERRANTE: &str = include_str!("../../assets/data/m5/ferrante.ron");
    const ENCOUNTER: &str = include_str!("../../assets/data/m5/encounter.ron");
    const FACTIONS: &str = include_str!("../../assets/data/m2/factions.ron");

    // Indices follow the order in city.ron.
    const MOLO: usize = 0;
    const PIAZZA: usize = 1;
    const SOTTOPONTE: usize = 3;
    const RIONE: usize = 4;
    const PORTA: usize = 5;

    fn new() -> Campaign {
        Campaign::from_ron(CITY, SCENARIO, &[VANNI, FERRANTE], ENCOUNTER, FACTIONS).unwrap()
    }

    /// Police raids are random: money tests switch them off.
    fn no_raids(c: &mut Campaign) {
        for b in &mut c.businesses {
            b.raid_chance = 0;
        }
    }

    fn talk_through(c: &mut Campaign) {
        while c.current_node().is_some() {
            c.choose(0).unwrap();
        }
    }

    #[test]
    fn the_game_data_loads_from_disk_with_both_bosses() {
        // The same relative paths the game uses, from the repo root.
        let c = Campaign::load(std::path::Path::new(DATA_DIR)).unwrap();
        assert_eq!(c.foes.len(), 2);
    }

    #[test]
    fn city_has_six_districts_two_gangs_and_four_businesses() {
        let c = new();
        assert_eq!(c.sites.len(), 6);
        assert_eq!(c.gangs.len(), 2);
        assert_eq!(c.businesses.len(), 4);
        assert_eq!(c.status(), Status::Playing);
    }

    #[test]
    fn full_loop_business_reaction_boss_and_conquest() {
        let mut c = new();
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        // The aggressive gang next door lacks the numbers and raids.
        assert_eq!(c.cash, 300 - 60 - 40);
        assert_eq!(c.gang("lupi").unwrap().relation, -10);
        c.recruit().unwrap();
        c.recruit().unwrap();
        c.challenge_boss(RIONE).unwrap();
        assert_eq!(c.act(Action::Fight), Err(Refusal::StillTalking));
        talk_through(&mut c);
        // Best odds (95%), fixed seed: this test is about the loop (the odds live in encounters).
        c.encounter_rules.fight.per_man = 100;
        c.men = 8;
        c.act(Action::Fight).unwrap();
        assert!(c.foes[0].defeated);
        assert_eq!(c.sites[RIONE].state.controller, Controller::Player);
        assert_eq!(c.men, 6);
        assert!(c.encounter.is_none());
    }

    #[test]
    fn a_failed_turn_keeps_the_encounter_open_until_the_boss_holds() {
        let mut c = new();
        c.challenge_boss(RIONE).unwrap();
        talk_through(&mut c);
        // Respect stays below the boss strength: Intimida always fails.
        c.respect = 30;
        c.foes[0].boss.strength = 40;
        for turn in 2..=c.encounter_rules.max_turns {
            c.act(Action::Intimidate).unwrap();
            assert_eq!(c.encounter.as_ref().unwrap().battle.turn, turn);
        }
        c.act(Action::Intimidate).unwrap();
        assert!(c.encounter.is_none());
        assert!(!c.foes[0].defeated);
        assert_eq!(
            c.sites[RIONE].state.controller,
            Controller::Gang("lupi".into())
        );
        let spent = (c.encounter_rules.intimidate.cost + c.encounter_rules.failed_respect)
            * c.encounter_rules.max_turns;
        assert_eq!(c.respect, 30 - spent);
    }

    #[test]
    fn a_refused_action_costs_nothing_and_keeps_the_turn() {
        let mut c = new();
        c.challenge_boss(RIONE).unwrap();
        talk_through(&mut c);
        c.cash = 10;
        assert_eq!(c.act(Action::Bribe), Err(Refusal::NoCash));
        assert_eq!(c.cash, 10);
        assert_eq!(c.encounter.as_ref().unwrap().battle.turn, 1);
    }

    #[test]
    fn each_gang_has_its_own_boss_and_dialogue() {
        let mut c = new();
        assert_eq!(c.guardian(PIAZZA).unwrap().id, "ferrante");
        assert_eq!(c.guardian(RIONE).unwrap().id, "vanni");
        assert_eq!(c.guardian(SOTTOPONTE), None);
        c.sites[MOLO].state.controller = Controller::Player;
        assert_eq!(c.attack(PIAZZA), Err(Refusal::BossGuarded));
        c.challenge_boss(PIAZZA).unwrap();
        assert_eq!(c.current_node().unwrap().speaker, "Nora Ferrante");
    }

    #[test]
    fn cautious_gang_fortifies_first_then_attacks_a_weak_district() {
        let mut c = new();
        let before = c.sites[PIAZZA].state.defense;
        c.open_business(MOLO, BusinessKind::Racket).unwrap();
        assert_eq!(c.sites[PIAZZA].state.defense, before + 1);
        assert_eq!(c.sites[MOLO].state.controller, Controller::Player);
        assert_eq!(c.gang("faro").unwrap().relation, -5);
    }

    #[test]
    fn aggressive_gang_takes_an_undefended_district() {
        let mut c = new();
        c.sites[SOTTOPONTE].state.defense = 1;
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        assert_eq!(
            c.sites[SOTTOPONTE].state.controller,
            Controller::Gang("lupi".into())
        );
        assert_eq!(c.sites[SOTTOPONTE].business, None);
        assert_eq!(c.status(), Status::Lost);
        assert_eq!(c.end_week(), Err(Refusal::GameOver));
    }

    #[test]
    fn business_requirements_are_enforced() {
        let mut c = new();
        assert_eq!(
            c.open_business(SOTTOPONTE, BusinessKind::Drugs),
            Err(Refusal::NoRespect)
        );
        assert_eq!(
            c.open_business(PORTA, BusinessKind::Racket),
            Err(Refusal::NotYours)
        );
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        assert_eq!(
            c.open_business(SOTTOPONTE, BusinessKind::Racket),
            Err(Refusal::Occupied)
        );
        assert_eq!(c.attack(RIONE), Err(Refusal::BossGuarded));
    }

    #[test]
    fn dialogue_entry_follows_the_relationship_and_retreat_is_free_to_call() {
        let mut c = new();
        c.gangs[1].relation = -50;
        c.challenge_boss(RIONE).unwrap();
        assert_eq!(c.current_node().unwrap().id, "ostile");
        assert_eq!(c.end_week(), Err(Refusal::InEncounter));
        c.act(Action::Retreat).unwrap();
        assert_eq!(c.respect, 2);
        assert!(c.encounter.is_none());
    }

    #[test]
    fn week_pays_rent_by_district_value() {
        let mut c = new();
        no_raids(&mut c);
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        let cash = c.cash;
        c.end_week().unwrap();
        // Rent 50 * value 90 = 45 dirty; upkeep 5 from clean money.
        assert_eq!(c.dirty, 45);
        assert_eq!(c.cash, cash - 5);
        assert_eq!(c.heat, 5 + 3);
        assert_eq!(c.week, 2);
    }

    #[test]
    fn laundering_turns_the_rent_into_clean_money() {
        let mut c = new();
        no_raids(&mut c);
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        c.sites[MOLO].state.controller = Controller::Player;
        c.sites[MOLO].business = Some(BusinessKind::Laundry);
        c.dirty = 55;
        let cash = c.cash;
        c.end_week().unwrap();
        // 55 in stock + 45 rent = 100 washed, 25 commission; upkeep 5 + 8.
        assert_eq!(c.dirty, 0);
        assert_eq!(c.cash, cash + 75 - 13);
    }

    #[test]
    fn hot_police_can_seize_a_business_and_arrest_the_local_boss() {
        let mut c = new();
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        c.heat_rules.seizure_chance = 100;
        c.heat_rules.district_loss_chance = 100;
        c.heat = 90;
        c.end_week().unwrap();
        assert_eq!(c.sites[SOTTOPONTE].business, None);
        assert_eq!(c.sites[SOTTOPONTE].state.controller, Controller::Nobody);
        assert_eq!(c.status(), Status::Lost);
    }

    #[test]
    fn assault_needs_more_men_than_the_defense() {
        let mut c = new();
        c.foes[0].defeated = true;
        c.attack(RIONE).unwrap();
        assert_eq!(c.sites[RIONE].state.controller, Controller::Player);
        assert_eq!(c.men, 7 - 2);
        c.attack(PORTA).unwrap();
        assert_eq!(c.men, 4);
        assert_eq!(
            c.sites[PORTA].state.controller,
            Controller::Gang("lupi".into())
        );
    }
}
