use bevy::prelude::*;
use bevy::window::WindowResolution;

use black_dominion::render::MapPlugin;
use black_dominion::ui::GameUiPlugin;
use black_dominion::{REFERENCE_RESOLUTION, WINDOW_TITLE};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: WINDOW_TITLE.into(),
                        resolution: WindowResolution::new(
                            REFERENCE_RESOLUTION.0,
                            REFERENCE_RESOLUTION.1,
                        ),
                        ..default()
                    }),
                    ..default()
                })
                // Pixel art: filtro nearest, mai linear (docs/handoff/M1.md §3).
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins((MapPlugin, GameUiPlugin))
        .run();
}
