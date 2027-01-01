//! Smoke test della scena: la mappa e la camera si costruiscono senza panic con i dati reali.

use bevy::input::InputPlugin;
use bevy::prelude::*;

use black_dominion::render::{MapPlugin, MapTile};

#[test]
fn map_scene_builds_without_panic() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, MapPlugin));
    app.update();

    let world = app.world_mut();
    let tiles = world
        .query_filtered::<(), With<MapTile>>()
        .iter(world)
        .count();
    // 20 quartieri su una griglia 5x4 di rettangoli 12x10 tile: mappa 60x40 coperta per intero.
    assert_eq!(tiles, 60 * 40);

    let cameras = world
        .query_filtered::<(), With<Camera2d>>()
        .iter(world)
        .count();
    assert_eq!(cameras, 1);
}
