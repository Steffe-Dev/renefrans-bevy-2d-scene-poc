use bevy::prelude::*;

use crate::map::generate::{PLAYER_BOTTOM, PLAYER_SIZE};

const GRAVITY: Vec2 = Vec2 { x: 0., y: -500. };
const FRICTION_COEFFICIENT: f32 = 1.5;
const COMPARISON_DELTA: f32 = 0.001;

#[derive(Component, Default, Debug)]
pub struct Physics {
    velocity: Vec2,
    forces: Vec<Force>,
    currently_grounded: bool,
}

impl Physics {
    pub fn apply_force(&mut self, force: Force) {
        if !self.has_force_with(&force.id) {
            self.forces.push(force);
        }
    }

    pub fn has_force_with(&self, id: &str) -> bool {
        self.forces.iter().any(|f| f.id == id)
    }

    pub fn is_grounded(&self) -> bool {
        self.currently_grounded
    }
}

#[derive(Default, Debug)]
pub struct Force {
    pub id: String,
    pub force: Vec2,
    pub force_timer: Timer,
}

pub fn apply_physics(time: Res<Time>, mut query: Query<(&mut Transform, &mut Physics)>) {
    let Ok((mut transform, mut physics)) = query.single_mut() else {
        return;
    };

    let delta = time.delta();
    for force in &mut physics.forces {
        force.force_timer.tick(delta);
    }

    physics
        .forces
        .retain(|force| !force.force_timer.is_finished());

    let dt = time.delta_secs();
    let mut f_net = physics.forces.iter().map(|force| force.force).sum::<Vec2>() + GRAVITY;

    // TODO: Hard-coded sprite size, find a better way
    if (transform.translation.y - PLAYER_BOTTOM) < COMPARISON_DELTA
        && physics.velocity.length() > 0.
    {
        let friction = if physics.velocity.x > 0. {
            Vec2 {
                x: -GRAVITY.abs().y * FRICTION_COEFFICIENT,
                y: 0.,
            }
        } else {
            Vec2 {
                x: GRAVITY.abs().y * FRICTION_COEFFICIENT,
                y: 0.,
            }
        };
        f_net += friction;
    }

    // 1. Calculate acceleration (F = ma). Assume m = 1 for now.
    let acceleration = f_net;

    // 2. Update velocity
    physics.velocity += acceleration * dt;

    // 4. Update position
    transform.translation.x += physics.velocity.x * dt;
    transform.translation.y += physics.velocity.y * dt;

    // TODO: Hard-coded sprite size, find a better way
    if transform.translation.y <= PLAYER_BOTTOM {
        // We are on the ground
        physics.velocity.y = 0.;
        transform.translation.y = PLAYER_BOTTOM;
        physics.currently_grounded = true;
    } else {
        physics.currently_grounded = false;
    }

    println!("{:?}", physics);
}
