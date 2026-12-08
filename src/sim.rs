//! Fixed-tick spine: Tier-3 survival systems (needs, temperature, ecology,
//! item durability) hang off `FixedUpdate` here later.
//!
//! The sim ticks at 20 Hz (one fixed step every 50 ms of virtual time).
//! Rationale: survival logic is deterministic and cheap, so it does not need
//! to run at render framerate; a fixed 20 Hz step keeps the CPU budget stable
//! on the 15 W i5-10210U and decouples sim speed from whatever the GPU can
//! push through the renderer.

use bevy::app::{App, FixedUpdate, Plugin};
use bevy::ecs::prelude::Resource;
use bevy::prelude::ResMut;
use bevy::time::{Fixed, Time};

/// Monotonically incremented once per fixed step. Tests use it to prove the
/// sim is advancing without a window or GPU.
#[derive(Resource, Default, Debug)]
pub struct SimTick(pub u64);

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(20.0))
            .insert_resource(SimTick::default())
            .add_systems(FixedUpdate, sim_tick);
    }
}

/// Advances the fixed simulation clock by one tick.
fn sim_tick(mut tick: ResMut<SimTick>) {
    tick.0 += 1;
}
