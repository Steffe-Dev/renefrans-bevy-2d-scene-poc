use bevy::prelude::*;

use super::physics::{GRAVITY, Physics};
use crate::{map::generate::PLAYER_BOTTOM, physics::utility::body_step::step_body};

const FRICTION_COEFFICIENT: f32 = 1.5;
const GROUND_TOLERANCE: f32 = 0.01;

pub fn apply_physics(time: Res<Time>, mut query: Query<(&mut Transform, &mut Physics)>) {
    let Ok((mut transform, mut physics)) = query.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    let net_force = physics.take_net_force();
    let total_impulse = physics.drain_impulse_into_total();

    apply_motion(&mut transform, &mut physics, net_force, total_impulse, dt);
}

fn apply_motion(
    transform: &mut Transform,
    physics: &mut Physics,
    net_force: Vec2,
    total_impulse: Vec2,
    dt: f32,
) {
    let stepped = step_body(
        transform.translation.truncate(),
        physics.velocity(),
        physics.is_grounded(),
        net_force,
        total_impulse,
        PLAYER_BOTTOM,
        GROUND_TOLERANCE,
        GRAVITY.abs().y * FRICTION_COEFFICIENT,
        dt,
    );

    transform.translation.x = stepped.position.x;
    transform.translation.y = stepped.position.y;
    physics.set_velocity(stepped.velocity);
    physics.set_grounded(stepped.grounded);
}

#[cfg(test)]
mod test_physics {
    use super::*;

    #[test]
    fn apply_motion_writes_the_step_and_keeps_z() {
        let mut transform = Transform::default();
        transform.translation = Vec3 {
            x: 0.,
            y: 100.,
            z: 20.,
        };
        let mut physics = Physics::default();
        let net_force = Vec2 { x: 10., y: 0. };
        let impulse = Vec2 { x: 0., y: 0. };
        apply_motion(&mut transform, &mut physics, net_force, impulse, 1.);
        assert_eq!(transform.translation, Vec3::new(10., 100., 20.));
        assert_eq!(physics.velocity(), Vec2::new(10., 0.));
        assert_eq!(physics.is_grounded(), false);
    }
}
