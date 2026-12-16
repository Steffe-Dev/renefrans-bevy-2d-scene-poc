use bevy::prelude::*;

pub(in crate::physics) const GRAVITY: Vec2 = Vec2 { x: 0., y: -500. };

#[derive(Resource)]
pub struct Ground {
    pub y: f32,
}

impl Ground {
    pub fn new(y: f32) -> Self {
        Self { y }
    }
}

#[derive(Component, Default, Debug)]
pub struct Physics {
    velocity: Vec2,
    forces: Vec<Vec2>,
    pending_impulses: Vec<Vec2>,
    currently_grounded: bool,
}

impl Physics {
    pub fn new(velocity: Vec2, currently_grounded: bool) -> Self {
        Self {
            velocity,
            currently_grounded,
            ..default()
        }
    }

    pub fn apply_force(&mut self, force: Vec2) {
        self.forces.push(force);
    }

    pub fn apply_impulse(&mut self, impulse: Vec2) {
        self.pending_impulses.push(impulse);
    }

    pub fn has_velocity(&self) -> bool {
        self.velocity.length() > 0.0
    }

    pub fn is_grounded(&self) -> bool {
        self.currently_grounded
    }

    pub fn velocity(&self) -> Vec2 {
        self.velocity
    }

    pub(in crate::physics) fn set_grounded(&mut self, new: bool) {
        self.currently_grounded = new;
    }

    pub(in crate::physics) fn drain_impulse_into_total(&mut self) -> Vec2 {
        self.pending_impulses.drain(..).sum::<Vec2>()
    }

    pub(in crate::physics) fn take_net_force(&mut self) -> Vec2 {
        self.forces.drain(..).sum::<Vec2>() + GRAVITY
    }

    pub(in crate::physics) fn set_velocity(&mut self, new: Vec2) {
        self.velocity = new;
    }
}

#[cfg(test)]
mod test_physics {
    use super::*;

    #[test]
    fn take_net_force_sums_then_clears() {
        let mut physics = Physics::default();
        physics.apply_force(Vec2::new(1500., 0.));
        physics.apply_force(Vec2::new(0., 20.));
        assert_eq!(physics.take_net_force(), Vec2::new(1500., -480.));
        assert_eq!(physics.take_net_force(), Vec2::new(0., -500.));
    }

    #[test]
    fn apply_force_keeps_each_push() {
        let mut physics = Physics::default();
        physics.apply_force(Vec2::new(10., 0.));
        physics.apply_force(Vec2::new(10., 0.));
        assert_eq!(physics.take_net_force(), Vec2::new(20., -500.));
    }

    #[test]
    fn apply_impulse_keeps_each_push() {
        let mut physics = Physics::default();
        physics.apply_impulse(Vec2::new(10., 10.));
        physics.apply_impulse(Vec2::new(10., 0.));
        assert_eq!(physics.drain_impulse_into_total(), Vec2::new(20., 10.));
        assert_eq!(physics.drain_impulse_into_total(), Vec2::ZERO);
    }
}
