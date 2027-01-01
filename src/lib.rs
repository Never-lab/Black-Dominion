//! Black Dominion: logica di gioco separata dal rendering.
//!
//! Le zone di stato (world, economy, factions, encounters, dialogue, save)
//! non importano Bevy rendering. `world` è la zona di M1: quartieri e stato.

pub mod render;
pub mod world;

/// Titolo della finestra principale.
pub const WINDOW_TITLE: &str = "Black Dominion";

/// Risoluzione di riferimento (docs/02-piano-sviluppo.md §1).
pub const REFERENCE_RESOLUTION: (u32, u32) = (1280, 720);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_title_is_game_name() {
        assert_eq!(WINDOW_TITLE, "Black Dominion");
    }

    #[test]
    fn reference_resolution_is_720p() {
        assert_eq!(REFERENCE_RESOLUTION, (1280, 720));
    }
}
