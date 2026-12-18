use bevy::prelude::*;

use crate::physics::utility::vertical_step::step_vertical;

const STATIC_FRICTION: f32 = 1000.;

#[derive(Debug, Default, PartialEq)]
pub(in crate::physics) struct BodyState {
    pub position: Vec2,
    pub velocity: Vec2,
    pub grounded: bool,
}

pub(in crate::physics) fn step_body(
    position: Vec2,
    velocity: Vec2,
    grounded: bool,
    net_force: Vec2,
    impulse: Vec2,
    ground_y: f32,
    tolerance: f32,
    friction: f32,
    dt: f32,
) -> BodyState {
    let mut result = BodyState {
        position,
        velocity,
        grounded,
    };

    let ground_contact = step_vertical(
        position.y,
        velocity.y,
        grounded,
        net_force.y,
        impulse.y,
        ground_y,
        tolerance,
        dt,
    );

    result.grounded = ground_contact.grounded;
    result.velocity.y = ground_contact.velocity_y;
    result.position.y = ground_contact.position_y;

    result.velocity.x += net_force.x * dt + impulse.x;

    if grounded {
        let friction = friction_magnitude(velocity.x, net_force.x, friction);
        apply_friction(&mut result.velocity.x, friction, dt);
    }

    result.position.x += result.velocity.x * dt;

    result
}

fn friction_magnitude(velocity_x: f32, net_force_x: f32, friction: f32) -> f32 {
    if velocity_x == 0. && net_force_x.abs() <= STATIC_FRICTION {
        STATIC_FRICTION
    } else {
        friction
    }
}

fn apply_friction(velocity: &mut f32, friction: f32, dt: f32) {
    let friction_delta = friction * dt;

    if velocity.abs() <= friction_delta {
        *velocity = 0.0;
    } else {
        *velocity -= velocity.signum() * friction_delta;
    }
}

#[cfg(test)]
mod test_step_body {

    use super::*;

    const GROUND_TOLERANCE: f32 = 0.01;
    const GROUND: f32 = 0.0;
    const DT: f32 = 1.0;

    #[test]
    fn airborne_horizontal() {
        assert_eq!(
            step_body(
                Vec2 { x: 0., y: 100. },
                Vec2 { x: 0., y: 0. },
                false,
                Vec2 { x: 10., y: 0. },
                Vec2 { x: 0., y: 0. },
                GROUND,
                GROUND_TOLERANCE,
                30.,
                DT,
            ),
            BodyState {
                position: Vec2 { x: 10., y: 100. },
                velocity: Vec2 { x: 10., y: 0. },
                grounded: false,
            }
        )
    }

    #[test]
    fn jump_still_applies_ground_friction() {
        assert_eq!(
            step_body(
                Vec2 { x: 0., y: 0. },
                Vec2 { x: 100., y: 0. },
                true,
                Vec2 { x: 0., y: -10. },
                Vec2 { x: 0., y: 400. },
                GROUND,
                GROUND_TOLERANCE,
                30.,
                DT,
            ),
            BodyState {
                position: Vec2 { x: 70., y: 400. },
                velocity: Vec2 { x: 70., y: 400. },
                grounded: false,
            }
        )
    }

    #[test]
    fn friction_can_stop_horizontal_velocity() {
        assert_eq!(
            step_body(
                Vec2 { x: 0., y: 0. },
                Vec2 { x: 20., y: 0. },
                true,
                Vec2 { x: 0., y: -500. },
                Vec2 { x: 0., y: 0. },
                GROUND,
                GROUND_TOLERANCE,
                30.,
                DT,
            ),
            BodyState {
                position: Vec2 { x: 0., y: 0. },
                velocity: Vec2 { x: 0., y: 0. },
                grounded: true,
            }
        )
    }

    mod test_static_friction {
        use super::*;

        const KINETIC_FRICTION: f32 = 750.;

        #[test]
        fn rest_with_force_inside_static_band() {
            let start_speed = 0.;
            let horizontal_force = STATIC_FRICTION;

            assert_eq!(
                step_body(
                    Vec2::new(0., 0.),
                    Vec2::new(start_speed, 0.),
                    true,
                    Vec2::new(horizontal_force, -500.),
                    Vec2::new(0., 0.),
                    GROUND,
                    GROUND_TOLERANCE,
                    KINETIC_FRICTION,
                    DT,
                ),
                BodyState {
                    position: Vec2::new(0., 0.),
                    velocity: Vec2::new(0., 0.),
                    grounded: true,
                }
            )
        }

        #[test]
        fn moving_with_force_inside_static_band() {
            let start_speed = 40.;
            let horizontal_force = STATIC_FRICTION;
            let position_x_0 = 0.;

            let velocity_x = kinetic_velocity(start_speed, horizontal_force);

            assert_eq!(
                step_body(
                    Vec2::new(position_x_0, 0.),
                    Vec2::new(start_speed, 0.),
                    true,
                    Vec2::new(horizontal_force, -500.),
                    Vec2::new(0., 0.),
                    GROUND,
                    GROUND_TOLERANCE,
                    KINETIC_FRICTION,
                    DT,
                ),
                BodyState {
                    position: Vec2::new(position_x_0 + velocity_x * DT, 0.),
                    velocity: Vec2::new(velocity_x, 0.),
                    grounded: true,
                }
            )
        }

        #[test]
        fn rest_with_force_above_static_band() {
            let start_speed = 0.;
            let horizontal_force = STATIC_FRICTION + 1.;
            let position_x_0 = 0.;

            let velocity_x = kinetic_velocity(start_speed, horizontal_force);

            assert_eq!(
                step_body(
                    Vec2::new(0., 0.),
                    Vec2::new(start_speed, 0.),
                    true,
                    Vec2::new(horizontal_force, -500.),
                    Vec2::new(0., 0.),
                    GROUND,
                    GROUND_TOLERANCE,
                    KINETIC_FRICTION,
                    DT,
                ),
                BodyState {
                    position: Vec2::new(position_x_0 + velocity_x * DT, 0.),
                    velocity: Vec2::new(velocity_x, 0.),
                    grounded: true,
                }
            )
        }

        fn kinetic_velocity(start_speed: f32, horizontal_force: f32) -> f32 {
            let speed = start_speed + horizontal_force * DT;
            let friction_delta = KINETIC_FRICTION * DT;
            if speed.abs() <= friction_delta {
                0.
            } else {
                speed - speed.signum() * friction_delta
            }
        }
    }
}
