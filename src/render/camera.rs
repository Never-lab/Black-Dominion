//! Camera 2D top-down: zoom con la rotella, pan con tasto destro/centrale o frecce/WASD.
//!
//! La logica numerica (zoom, limiti) è in funzioni pure, testate senza finestra.

use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;

use super::map::MapHalfExtent;

pub const MIN_SCALE: f32 = 0.5;
pub const MAX_SCALE: f32 = 3.0;
/// Variazione di scala per ogni unità di rotella.
const ZOOM_PER_UNIT: f32 = 0.1;
/// Velocità del pan da tastiera, in pixel di schermo al secondo.
const KEY_PAN_PX_PER_S: f32 = 400.0;
/// Margine oltre il bordo della mappa in cui la camera può spingersi, in unità di mondo.
const MAP_MARGIN: f32 = 64.0;

/// Nuova scala dopo un movimento di rotella. `wheel_y > 0` ingrandisce (scala più piccola).
pub fn zoom_scale(current: f32, wheel_y: f32) -> f32 {
    (current * (1.0 - wheel_y * ZOOM_PER_UNIT)).clamp(MIN_SCALE, MAX_SCALE)
}

/// Limita la posizione della camera a un rettangolo attorno alla mappa.
pub fn clamp_to_map(pos: Vec2, map_half: Vec2) -> Vec2 {
    let lim = map_half + Vec2::splat(MAP_MARGIN);
    pos.clamp(-lim, lim)
}

pub(crate) fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// A Bevy system takes one parameter per resource it reads.
#[allow(clippy::too_many_arguments)]
pub(crate) fn camera_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion: MessageReader<MouseMotion>,
    mut wheel: MessageReader<MouseWheel>,
    half: Res<MapHalfExtent>,
    egui: Option<Res<EguiWantsInput>>,
    mut camera: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Ok((mut tf, mut proj)) = camera.single_mut() else {
        return;
    };
    let Projection::Orthographic(ortho) = proj.as_mut() else {
        return;
    };

    // Scrolling or dragging over a HUD window must not move the map.
    let over_ui = egui.is_some_and(|e| e.wants_any_pointer_input());
    for ev in wheel.read() {
        if !over_ui {
            ortho.scale = zoom_scale(ortho.scale, ev.y);
        }
    }

    let drag: Vec2 = motion.read().map(|e| e.delta).sum();
    let scale = ortho.scale;
    let mut delta = Vec2::ZERO;
    if !over_ui && (mouse.pressed(MouseButton::Right) || mouse.pressed(MouseButton::Middle)) {
        // Il mondo segue il mouse: la camera va nel verso opposto, con y di mondo verso l'alto.
        delta += Vec2::new(-drag.x, drag.y) * scale;
    }

    let mut dir = Vec2::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        dir.y -= 1.0;
    }
    if dir != Vec2::ZERO {
        delta += dir.normalize() * KEY_PAN_PX_PER_S * scale * time.delta_secs();
    }

    let pos = tf.translation.truncate() + delta;
    let clamped = clamp_to_map(pos, half.0);
    tf.translation.x = clamped.x;
    tf.translation.y = clamped.y;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_up_zooms_in_and_is_clamped() {
        let s = zoom_scale(1.0, 1.0);
        assert!(s < 1.0);
        assert_eq!(zoom_scale(MIN_SCALE, 10.0), MIN_SCALE);
        assert_eq!(zoom_scale(MAX_SCALE, -10.0), MAX_SCALE);
    }

    #[test]
    fn wheel_down_zooms_out() {
        assert!(zoom_scale(1.0, -1.0) > 1.0);
    }

    #[test]
    fn camera_stays_near_the_map() {
        let half = Vec2::new(480.0, 320.0);
        let far = clamp_to_map(Vec2::new(5000.0, -5000.0), half);
        assert_eq!(far, Vec2::new(half.x + MAP_MARGIN, -(half.y + MAP_MARGIN)));
        assert_eq!(clamp_to_map(Vec2::ZERO, half), Vec2::ZERO);
    }
}
