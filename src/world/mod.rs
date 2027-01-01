//! Zona `world`: quartieri, adiacenza, stato del quartiere.
//!
//! Non importa Bevy rendering (docs/02-piano-sviluppo.md §2). I dati vengono da
//! `assets/data/districts.ron`.

pub mod district;
pub mod state;

pub use district::{
    adjacency, contains_tile, load_districts, parse_districts, District, DistrictKind, LoadError,
    TilePos,
};
pub use state::{transfer_control, ControlChange, Controller, DistrictState, StateError};
