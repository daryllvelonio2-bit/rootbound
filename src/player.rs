//! Player avatar and movement, kept in two stages:
//!   input → `MoveIntent`   (this file, `player_input_intent`)
//!   `MoveIntent` → motion  (this file, `player_move`)
//!
//! Later milestones insert stamina, weight and injuries between these two
//! systems without touching either one.

use bevy::app::{FixedUpdate, Plugin};
use bevy::ecs::prelude::{Component, Query, Res, With};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::math::Vec3;
use bevy::time::Time;
use bevy::transform::components::Transform;

use crate::rig::CameraRig;

/// Marker component on the player avatar entity.
#[derive(Component, Debug, Default, Copy, Clone)]
pub struct Player;

/// Desired movement direction on the world X/Z plane, written by the input
/// system and consumed by the movement system. Not a velocity yet — speed is
/// applied separately in `player_move`.
#[derive(Component, Debug, Default, Copy, Clone)]
pub struct MoveIntent(pub Vec3);

/// Movement speed in world units per second.
#[derive(Component, Debug, Default, Copy, Clone)]
pub struct Speed(pub f32);

pub struct PlayerPlugin;

/// Default avatar speed in world units per second. Single source of truth:
/// the spawn site in `render.rs` uses this constant rather than a literal, so
/// it can never drift from the documented value.
pub const PLAYER_SPEED: f32 = 4.0;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        // The rig is created here (not only in the camera plugin) so that the
        // headless test app, which has no camera, can still drive movement.
        app.init_resource::<CameraRig>();

        // Explicitly ordered: `player_input_intent` must run before
        // `player_move` in the same tick. Without `.chain()` the order is
        // ambiguous, so the idle (zero) intent could overwrite a real one
        // before it is consumed and the player would stutter or freeze.
        app.add_systems(FixedUpdate, (player_input_intent, player_move).chain());
    }
}

/// Reads WASD into `MoveIntent` at the sim rate (FixedUpdate).
///
/// Movement is **camera-relative**: `W` always walks away from the camera, so
/// orbiting the rig re-aims the controls the way a third-person game should.
fn player_input_intent(
    input: Res<ButtonInput<KeyCode>>,
    rig: Res<CameraRig>,
    mut q: Query<&mut MoveIntent, With<Player>>,
) {
    let mut axial = 0.0;
    if input.pressed(KeyCode::KeyW) {
        axial += 1.0;
    }
    if input.pressed(KeyCode::KeyS) {
        axial -= 1.0;
    }

    let mut lateral = 0.0;
    if input.pressed(KeyCode::KeyD) {
        lateral += 1.0;
    }
    if input.pressed(KeyCode::KeyA) {
        lateral -= 1.0;
    }

    let intent = (rig.forward() * axial + rig.right() * lateral).clamp_length_max(1.0);
    for mut move_intent in &mut q {
        move_intent.0 = intent;
    }
}

/// Integrates `MoveIntent × Speed` into `Transform` at the sim rate.
fn player_move(mut q: Query<(&MoveIntent, &Speed, &mut Transform), With<Player>>, time: Res<Time>) {
    for (intent, speed, mut transform) in &mut q {
        // In `FixedUpdate` `Res<Time>` is `Time<Fixed>`, so `delta_secs()` is
        // exactly the 20 Hz step — frame-rate independent motion.
        transform.translation += intent.0 * speed.0 * time.delta_secs();
    }
}
