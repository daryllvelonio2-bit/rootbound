//! Global application state: `Loading` → `Playing` ↔ `Paused`.
//!
//! `NextState` transitions are the hook the sim (and later milestones) use to
//! change modes — e.g. pausing when the window loses focus or on a key press.

use bevy::app::{App, Plugin, Update};
use bevy::ecs::prelude::{Res, ResMut};
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::state::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Playing,
    Paused,
}

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_systems(OnEnter(AppState::Loading), enter_loading)
            .add_systems(OnExit(AppState::Playing), exit_playing)
            .add_systems(Update, toggle_pause);
    }
}

/// No assets to load in M0: boot straight into the sim as soon as we enter
/// `Loading`, so the fixed tick starts running immediately.
fn enter_loading(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Playing);
}

/// Placeholder exit hook for `Playing`: future milestones despawn sim-owned
/// entities here instead of leaking them across state changes.
fn exit_playing() {}

/// Key toggle: `P` pauses/unpauses the simulation. Kept out of the fixed tick
/// itself — input is read in `Update`, the state change is applied by the
/// state machine on the next transition schedule.
fn toggle_pause(
    input: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if input.just_pressed(KeyCode::KeyP) {
        let target = match state.get() {
            AppState::Playing => AppState::Paused,
            AppState::Paused | AppState::Loading => AppState::Playing,
        };
        next.set(target);
    }
}
