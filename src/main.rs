use bevy::prelude::*;
use bevy::window::WindowResolution;

use black_dominion::{REFERENCE_RESOLUTION, WINDOW_TITLE};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: WINDOW_TITLE.into(),
                resolution: WindowResolution::new(REFERENCE_RESOLUTION.0, REFERENCE_RESOLUTION.1),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_camera)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
