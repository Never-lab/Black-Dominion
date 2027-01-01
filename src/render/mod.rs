//! Zona `render`: tile map e camera 2D (docs/02-piano-sviluppo.md §2 e §3 M1).
//!
//! Legge lo stato del mondo e lo disegna. Nessuna regola di gioco qui.

use bevy::prelude::*;

pub mod camera;
pub mod map;

pub use map::{MapHalfExtent, MapSource, MapTile, DISTRICTS_FILE, TILE_PX};

/// Plugin della mappa: camera, tile map dai quartieri, controlli di navigazione.
pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapHalfExtent>()
            .init_resource::<MapSource>()
            .add_systems(Startup, (camera::setup_camera, map::spawn_map))
            .add_systems(Update, camera::camera_controls);
    }
}
