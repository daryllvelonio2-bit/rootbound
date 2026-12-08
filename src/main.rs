use bevy::app::App;
use rootbound::{
    camera::ThirdPersonCameraPlugin, perf::configured_default_plugins, player::PlayerPlugin,
    render::WorldPlugin, sim::SimPlugin, state::StatePlugin,
};

fn main() {
    App::new()
        .add_plugins(configured_default_plugins())
        .add_plugins((
            StatePlugin,
            SimPlugin,
            PlayerPlugin,
            ThirdPersonCameraPlugin,
            WorldPlugin,
        ))
        .run();
}
