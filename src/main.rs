use bevy::app::App;
use rootbound::{
    perf::configured_default_plugins, player::PlayerPlugin, render::RenderPlugin, sim::SimPlugin,
    state::StatePlugin,
};

fn main() {
    App::new()
        .add_plugins(configured_default_plugins())
        .add_plugins((StatePlugin, SimPlugin, PlayerPlugin, RenderPlugin))
        .run();
}
