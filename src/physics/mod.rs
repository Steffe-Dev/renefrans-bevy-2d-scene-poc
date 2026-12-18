use bevy::prelude::*;

mod apply_physics;
mod check_for_bump;
mod physics;
mod utility;

pub(crate) use apply_physics::apply_physics;
pub use physics::{Ground, Physics};

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) -> () {
        app.add_systems(FixedUpdate, apply_physics::apply_physics);
    }
}
