use bevy::prelude::*;

mod mapper;

pub use mapper::Controls;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<mapper::Controls>()
            .add_systems(Update, mapper::capture_input);
    }
}
