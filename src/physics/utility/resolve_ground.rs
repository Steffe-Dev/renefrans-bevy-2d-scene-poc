use super::ground_contact::GroundContact;

pub(in crate::physics) fn resolve_ground(
    position_y: f32,
    velocity_y: f32,
    ground_y: f32,
    tolerance: f32,
) -> GroundContact {
    let touching_ground = position_y <= ground_y + tolerance;

    if touching_ground && velocity_y <= 0.0 {
        GroundContact {
            position_y: ground_y,
            velocity_y: 0.0,
            grounded: true,
        }
    } else {
        GroundContact {
            position_y,
            velocity_y,
            grounded: false,
        }
    }
}

#[cfg(test)]
mod test_resolve_ground {
    use super::GroundContact;

    const GROUND_TOLERANCE: f32 = 0.01;
    const GROUND: f32 = 0.0;

    const GROUNDED: GroundContact = GroundContact {
        position_y: GROUND,
        velocity_y: 0.0,
        grounded: true,
    };

    #[test]
    fn resting() {
        let position_y = GROUND;
        let velocity_y = 0.0;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GROUNDED
        );
    }

    #[test]
    fn penetrating() {
        let position_y = GROUND - 5.;
        let velocity_y = -100.;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GROUNDED
        );
    }

    #[test]
    fn takeoff_inside_the_band() {
        let position_y = GROUND + 0.001;
        let velocity_y = 400.;
        let grounded = false;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GroundContact {
                position_y,
                velocity_y,
                grounded
            }
        );
    }

    #[test]
    fn airborne() {
        let position_y = GROUND + 10.0;
        let velocity_y = -20.;
        let grounded = false;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GroundContact {
                position_y,
                velocity_y,
                grounded
            }
        );
    }

    #[test]
    fn falling_into_the_band() {
        let position_y = GROUND + 0.005;
        let velocity_y = -20.;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GROUNDED,
        );
    }

    #[test]
    fn hovering_just_above_the_band() {
        let position_y = GROUND + GROUND_TOLERANCE + 1e-4;
        let velocity_y = 0.0;
        let grounded = false;
        assert_eq!(
            resolve_ground_with_constants(position_y, velocity_y),
            GroundContact {
                position_y,
                velocity_y,
                grounded
            }
        );
    }

    fn resolve_ground_with_constants(position_y: f32, velocity_y: f32) -> GroundContact {
        super::resolve_ground(position_y, velocity_y, GROUND, GROUND_TOLERANCE)
    }
}
