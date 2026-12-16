use bevy::prelude::*;

use crate::characters::MovementPlugin;
use crate::controls::ControlsPlugin;
use crate::physics::PhysicsPlugin;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) -> () {
        app.add_plugins((ControlsPlugin, MovementPlugin, PhysicsPlugin));
    }
}
