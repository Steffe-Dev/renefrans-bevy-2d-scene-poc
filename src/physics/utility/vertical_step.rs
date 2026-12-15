use crate::physics::utility::resolve_ground::resolve_ground;

use super::ground_contact::GroundContact;

pub(in crate::physics) fn step_vertical(
    position_y: f32,
    velocity_y: f32,
    grounded: bool,
    net_force_y: f32,
    impulse_y: f32,
    ground_y: f32,
    tolerance: f32,
    dt: f32,
) -> GroundContact {
    let mut new_position_y = position_y;
    let mut new_velocity_y = velocity_y;

    if grounded && net_force_y <= 0. {
        new_velocity_y = 0.
    } else {
        new_velocity_y += net_force_y * dt;
    }

    new_velocity_y += impulse_y;

    new_position_y += new_velocity_y * dt;

    resolve_ground(new_position_y, new_velocity_y, ground_y, tolerance)
}

#[cfg(test)]
mod test_step_vertical {
    use super::{GroundContact, step_vertical};

    const GROUND_TOLERANCE: f32 = 0.01;
    const GROUND: f32 = 0.0;
    const DT: f32 = 1.0;

    #[test]
    fn airborne_no_contact() {
        assert_eq!(
            step_vertical(100., 0., false, -10., 0., GROUND, GROUND_TOLERANCE, DT),
            GroundContact {
                position_y: 90.,
                velocity_y: -10.,
                grounded: false
            }
        );
    }

    #[test]
    fn jump() {
        assert_eq!(
            step_vertical(0., 0., true, -10., 400., GROUND, GROUND_TOLERANCE, DT),
            GroundContact {
                position_y: 400.,
                velocity_y: 400.,
                grounded: false
            }
        );
    }

    #[test]
    fn stay_supported_once_landed() {
        let mut result: GroundContact = step_vertical(
            0.,
            0.,
            false,
            -500.,
            0.,
            GROUND,
            GROUND_TOLERANCE,
            1.0 / 60.,
        );

        for _ in 0..10 {
            assert_eq!(
                result,
                GroundContact {
                    position_y: 0.,
                    velocity_y: 0.,
                    grounded: true
                }
            );
            result = step_vertical(
                result.position_y,
                result.velocity_y,
                result.grounded,
                -500.,
                0.,
                GROUND,
                GROUND_TOLERANCE,
                1.0 / 60.,
            );
        }
        assert_eq!(
            result,
            GroundContact {
                position_y: 0.,
                velocity_y: 0.,
                grounded: true
            }
        );
    }
}
