//! Tile map: disegna i quartieri come griglia di tile da 16 px.
//!
//! Solo lettura dei dati del mondo: nessuna regola di gioco qui.
//! Colori placeholder per tipo di quartiere; nessun asset grafico (docs/asset-register.md).

use bevy::prelude::*;
use std::path::PathBuf;

use crate::world::{contains_tile, load_districts, District, DistrictKind, TilePos};

/// Lato di un tile in pixel (docs/02-piano-sviluppo.md §1).
pub const TILE_PX: f32 = 16.0;

/// Percorso dei dati dei quartieri, relativo alla cartella di lavoro (esegui dalla radice del repo).
pub const DISTRICTS_FILE: &str = "assets/data/districts.ron";

/// Semi-dimensione della mappa in unità di mondo: serve alla camera per non uscire dalla mappa.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct MapHalfExtent(pub Vec2);

/// City file drawn on the map; defaults to the 20 districts of M1.
#[derive(Resource, Debug, Clone)]
pub struct MapSource(pub PathBuf);

impl Default for MapSource {
    fn default() -> Self {
        Self(PathBuf::from(DISTRICTS_FILE))
    }
}

/// A map tile: which district it belongs to and whether it sits on the district border.
#[derive(Component)]
pub struct MapTile {
    pub district: usize,
    pub border: bool,
}

/// Tile under a world position, the inverse of [`tile_center_world`].
pub fn world_to_tile(pos: Vec2, map_half: Vec2) -> TilePos {
    (
        ((pos.x + map_half.x) / TILE_PX).floor() as i32,
        ((map_half.y - pos.y) / TILE_PX).floor() as i32,
    )
}

/// Colore placeholder di un tile. `border` scurisce il bordo tra quartieri.
pub fn tile_color(kind: DistrictKind, border: bool) -> Color {
    let (r, g, b) = match kind {
        DistrictKind::Porto => (0.18, 0.30, 0.42),
        DistrictKind::Centro => (0.35, 0.22, 0.30),
        DistrictKind::Periferia => (0.28, 0.28, 0.22),
    };
    let k = if border { 0.6 } else { 1.0 };
    Color::srgb(r * k, g * k, b * k)
}

/// Dimensione della mappa in tile, dal vertice più a destra e più in basso di tutti i poligoni.
pub fn map_size(districts: &[District]) -> TilePos {
    districts
        .iter()
        .flat_map(|d| d.polygon.iter())
        .fold((0, 0), |(mx, my), &(x, y)| (mx.max(x), my.max(y)))
}

/// Quartiere che possiede ogni tile: indice in `districts`, ordine per righe (`index = y * w + x`).
pub fn owner_grid(districts: &[District], size: TilePos) -> Vec<Option<usize>> {
    let (w, h) = (size.0 as usize, size.1 as usize);
    (0..w * h)
        .map(|i| {
            let tile = ((i % w) as i32, (i / w) as i32);
            districts
                .iter()
                .position(|d| contains_tile(&d.polygon, tile))
        })
        .collect()
}

/// Vero se il tile confina con un tile di un altro quartiere o con il bordo della mappa.
pub fn is_border(owner: &[Option<usize>], size: TilePos, tile: TilePos) -> bool {
    let me = owner[(tile.1 * size.0 + tile.0) as usize];
    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
        let (nx, ny) = (tile.0 + dx, tile.1 + dy);
        if nx < 0 || ny < 0 || nx >= size.0 || ny >= size.1 {
            return true;
        }
        owner[(ny * size.0 + nx) as usize] != me
    })
}

/// Centro del tile in unità di mondo, con il centro della mappa nell'origine e y verso l'alto.
pub fn tile_center_world(tile: TilePos, size: TilePos) -> Vec2 {
    let x = (tile.0 as f32 + 0.5 - size.0 as f32 / 2.0) * TILE_PX;
    let y = (size.1 as f32 / 2.0 - tile.1 as f32 - 0.5) * TILE_PX;
    Vec2::new(x, y)
}

pub(crate) fn spawn_map(
    mut commands: Commands,
    mut half: ResMut<MapHalfExtent>,
    source: Res<MapSource>,
) {
    let districts = match load_districts(&source.0) {
        Ok(d) => d,
        Err(e) => {
            error!("mappa non caricata: {e}");
            return;
        }
    };
    let size = map_size(&districts);
    half.0 = Vec2::new(size.0 as f32, size.1 as f32) * TILE_PX / 2.0;

    let owner = owner_grid(&districts, size);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let Some(di) = owner[(y * size.0 + x) as usize] else {
                continue;
            };
            let kind = districts[di].kind;
            let border = is_border(&owner, size, (x, y));
            let pos = tile_center_world((x, y), size).extend(0.0);
            commands.spawn((
                Sprite::from_color(tile_color(kind, border), Vec2::splat(TILE_PX)),
                Transform::from_translation(pos),
                MapTile {
                    district: di,
                    border,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(id: &str, x: i32, y: i32) -> District {
        District {
            id: id.into(),
            name: id.into(),
            kind: DistrictKind::Centro,
            polygon: vec![(x, y), (x + 2, y), (x + 2, y + 2), (x, y + 2)],
            entry: (x, y),
        }
    }

    #[test]
    fn world_to_tile_inverts_tile_center() {
        let size = (36, 20);
        let half = Vec2::new(size.0 as f32, size.1 as f32) * TILE_PX / 2.0;
        for tile in [(0, 0), (35, 19), (12, 10)] {
            assert_eq!(world_to_tile(tile_center_world(tile, size), half), tile);
        }
    }

    #[test]
    fn map_size_is_max_vertex() {
        let ds = vec![square("a", 0, 0), square("b", 2, 0)];
        assert_eq!(map_size(&ds), (4, 2));
    }

    #[test]
    fn owner_grid_assigns_each_tile() {
        let ds = vec![square("a", 0, 0), square("b", 2, 0)];
        let owner = owner_grid(&ds, (4, 2));
        assert_eq!(
            owner,
            vec![
                Some(0),
                Some(0),
                Some(1),
                Some(1),
                Some(0),
                Some(0),
                Some(1),
                Some(1)
            ]
        );
    }

    #[test]
    fn border_marks_tiles_next_to_another_district_or_map_edge() {
        let ds = vec![square("a", 0, 0), square("b", 2, 0)];
        let owner = owner_grid(&ds, (4, 2));
        // (1,0) confina con b a destra: bordo.
        assert!(is_border(&owner, (4, 2), (1, 0)));
        // (0,0) tocca il bordo sinistro della mappa: bordo.
        assert!(is_border(&owner, (4, 2), (0, 0)));
    }

    #[test]
    fn tile_center_puts_map_center_at_origin() {
        // Mappa 2x2 tile: il centro del tile (0,0) sta in alto a sinistra, quello (1,1) in basso a destra.
        let tl = tile_center_world((0, 0), (2, 2));
        let br = tile_center_world((1, 1), (2, 2));
        assert_eq!(tl, Vec2::new(-8.0, 8.0));
        assert_eq!(br, Vec2::new(8.0, -8.0));
    }
}
