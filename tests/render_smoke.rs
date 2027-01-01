//! Smoke test della scena: la mappa e la camera si costruiscono senza panic con i dati reali.

use bevy::input::InputPlugin;
use bevy::prelude::*;

use black_dominion::render::{MapPlugin, MapSource, MapTile};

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

#[test]
fn m2_city_scene_covers_six_districts() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, MapPlugin))
        .insert_resource(MapSource("assets/data/m2/city.ron".into()));
    app.update();

    let world = app.world_mut();
    let mut query = world.query::<&MapTile>();
    let districts: Vec<usize> = query.iter(world).map(|t| t.district).collect();
    assert_eq!(districts.len(), 36 * 20);
    assert_eq!(districts.iter().max(), Some(&5));
}
