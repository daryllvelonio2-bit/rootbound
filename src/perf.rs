//! CPU-smoothness policy for the 15 W i5-10210U (4c/8t, shared 7.6 GiB RAM).
//!
//! Caps Bevy's task pools to a small thread count instead of the default
//! all-core fan-out, and configures the window. Every setting carries a
//! one-line reason.

use bevy::app::{PluginGroup, PluginGroupBuilder, TaskPoolOptions, TaskPoolPlugin};
use bevy::prelude::DefaultPlugins;
use bevy::window::{Window, WindowPlugin, WindowResolution};

/// Thread count rationale: the i5-10210U has 4 physical cores. Pinning all
/// Bevy pools to 4 threads stops the scheduler from over-subscribing the CPU
/// and leaving no headroom for the render thread, winit and the OS.
///
/// `TaskPoolOptions::with_num_threads` sets both the minimum and the maximum,
/// so `available_parallelism` is clamped to exactly this value — on this 8
/// logical-core part the cap genuinely applies rather than being advisory.
pub const THREAD_COUNT: usize = 4;

/// Window title shown by the compositor / task switcher.
pub const WINDOW_TITLE: &str = "Rootbound";

/// Target render resolution: 1280x720. 720p is the deliberate budget for the
/// integrated GPU (Intel UHD CML GT2), which has no dedicated VRAM.
pub const WINDOW_WIDTH: u32 = 1280;

/// See [`WINDOW_WIDTH`].
pub const WINDOW_HEIGHT: u32 = 720;

/// Task-pool configuration on its own, so the values can be asserted by a test
/// without booting a renderer.
pub fn task_pool_plugin() -> TaskPoolPlugin {
    TaskPoolPlugin {
        task_pool_options: TaskPoolOptions::with_num_threads(THREAD_COUNT),
    }
}

/// Window configuration on its own, for the same reason as
/// [`task_pool_plugin`].
pub fn window_plugin() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            title: WINDOW_TITLE.into(),
            resolution: WindowResolution::new(WINDOW_WIDTH, WINDOW_HEIGHT),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Returns `DefaultPlugins` with the window and task-pool settings baked in.
///
/// `.set(..)` replaces the plugin already inside the group, which is what
/// makes double-adding `WindowPlugin` / `TaskPoolPlugin` impossible — calling
/// `add_plugins` with either of them after `DefaultPlugins` would panic or
/// silently duplicate the window and the pools.
///
/// The return type is `PluginGroupBuilder` rather than `DefaultPlugins`,
/// because `.set(..)` produces a builder. `PluginGroupBuilder` implements
/// `PluginGroup`, so it can be passed straight to `App::add_plugins`.
pub fn configured_default_plugins() -> PluginGroupBuilder {
    DefaultPlugins.set(task_pool_plugin()).set(window_plugin())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Proves the window opens at the documented title and 720p size. Asserts
    /// the values we configure rather than building `DefaultPlugins`, which
    /// would need a display and a GPU and therefore cannot run in CI.
    #[test]
    fn window_is_configured_for_720p() {
        let plugin = window_plugin();
        let primary = plugin
            .primary_window
            .expect("a primary window must be configured");

        assert_eq!(primary.title, WINDOW_TITLE);
        assert_eq!(primary.resolution.width(), WINDOW_WIDTH as f32);
        assert_eq!(primary.resolution.height(), WINDOW_HEIGHT as f32);
    }

    /// Proves the task pools are capped (both bounds pinned to the constant),
    /// which is what keeps the 15 W CPU from being oversubscribed.
    #[test]
    fn task_pools_are_capped_to_physical_cores() {
        let options = task_pool_plugin().task_pool_options;

        assert_eq!(options.min_total_threads, THREAD_COUNT);
        assert_eq!(options.max_total_threads, THREAD_COUNT);
    }
}
