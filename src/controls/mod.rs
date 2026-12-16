use bevy::{input::InputSystems, prelude::*};

mod mapper;

pub use mapper::Controls;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) -> () {
        app.init_resource::<mapper::Controls>()
            .add_systems(PreUpdate, mapper::capture_input.after(InputSystems));
    }
}
