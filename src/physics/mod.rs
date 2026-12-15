use bevy::prelude::*;

pub(crate) mod apply_physics;
mod physics;
mod utility;

pub use physics::Physics;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_physics::apply_physics);
    }
}
