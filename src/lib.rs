//! Rootbound — M0 scaffold.
//! Windowless-testable game logic: all gameplay systems live in the `state`,
//! `player`, `sim` and `render` plugins; `render` is windowed-only and not
//! included in `headless_app()`, so tests step the simulation without a
//! display or GPU.

pub mod camera;
pub mod perf;
pub mod player;
pub mod render;
pub mod rig;
pub mod sim;
pub mod state;
pub mod texture;
pub mod tree;

use bevy::app::{App, Plugin};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::MinimalPlugins;
use bevy::state::app::StatesPlugin;

/// Logic-only plugin group: state, fixed-tick sim, player input/movement.
///
/// Wired onto `MinimalPlugins` by [`headless_app`] and onto `DefaultPlugins`
/// by `main`, plus the windowed `render` plugin.
pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((state::StatePlugin, sim::SimPlugin, player::PlayerPlugin));
    }
}

/// Builds an application with no window and no renderer: `MinimalPlugins`
/// plus the game's logic plugins (state, sim, player).
///
/// Used by unit tests to step the fixed-tick simulation with
/// `app.update()` on a headless machine — no display, no GPU, no winit.
/// This has the same dependency graph as the windowed app (Bevy is not
/// optional), but skips window/renderer startup so tests run without a
/// display or GPU.
pub fn headless_app() -> App {
    let mut app = App::new();
    // `MinimalPlugins` does not include `StatesPlugin`, but `init_state` (used
    // by `StatePlugin`) panics without the `StateTransition` schedule it adds,
    // so the headless app must bring it along explicitly.
    app.add_plugins((MinimalPlugins, StatesPlugin));
    // `MinimalPlugins` has no `InputPlugin`, so the input resource the player
    // systems read must be inserted explicitly. With no events it stays empty,
    // which is exactly the "no keys held" baseline the tests want.
    app.init_resource::<ButtonInput<KeyCode>>();
    app.add_plugins(GamePlugins);
    app
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyCode;
    use bevy::prelude::Transform;
    use bevy::time::{Fixed, Time, TimeUpdateStrategy};

    /// Makes every `app.update()` run the fixed loop exactly once.
    ///
    /// This is Bevy's own deterministic test hook: no sleeping, no reliance on
    /// wall-clock time, and it exercises the real `RunFixedMainLoop` ->
    /// `FixedMain` -> `FixedUpdate` path rather than hand-running a schedule.
    fn headless_app_stepping() -> App {
        let mut app = headless_app();
        app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
        // The first `update()` is a startup frame: no time has elapsed yet, so
        // the fixed loop does not run. Prime it here, once, so that every
        // update a test makes afterwards advances the sim by exactly one tick.
        app.update();
        app
    }

    /// (a) Proves the fixed clock is configured at 20 Hz — the `Time<Fixed>`
    /// timestep is exactly 1/20 s.
    #[test]
    fn fixed_clock_is_20_hz() {
        let app = headless_app();
        let fixed_time = app.world().resource::<Time<Fixed>>();
        assert!((fixed_time.timestep().as_secs_f32() - 0.05).abs() < f32::EPSILON);
    }

    /// (b) Proves `SimTick` advances — after advancing virtual time by one
    /// fixed step and updating, the counter increments.
    #[test]
    fn sim_tick_advances() {
        let mut app = headless_app_stepping();
        let initial_tick = app.world().resource::<sim::SimTick>().0;

        // One update == exactly one fixed step, so the counter must advance.
        app.update();

        let new_tick = app.world().resource::<sim::SimTick>().0;
        assert_eq!(new_tick, initial_tick + 1, "SimTick should increment by 1");
    }

    /// (c) Proves player movement — spawn a Player with MoveIntent/Speed,
    /// advance one fixed step, and assert the transform moved by the expected
    /// distance (speed * fixed_dt = 4.0 * 0.05 = 0.2 units).
    #[test]
    fn player_moves_in_fixed_update() {
        let mut app = headless_app_stepping();

        let entity = app
            .world_mut()
            .spawn((
                player::Player,
                player::MoveIntent::default(),
                player::Speed(player::PLAYER_SPEED),
                Transform::from_xyz(0.0, 0.0, 0.0),
            ))
            .id();

        // Hold D for the tick: input -> MoveIntent (+X) -> motion, which also
        // exercises the intent/move ordering fix.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);

        app.update();

        let moved = app.world().get::<Transform>(entity).unwrap().translation.x;
        let expected = player::PLAYER_SPEED * 0.05; // speed * one 20 Hz step
        assert!(
            (moved - expected).abs() < 1e-5,
            "player should move {expected} units in one fixed step, moved {moved}"
        );
    }
}
