use bevy::prelude::*;

use crate::{
    characters::{
        Player,
        animation::{AnimationController, AnimationState, Facing},
        config::AnimationType,
    },
    controls::Controls,
    physics::{Physics, apply_physics},
};

#[derive(Resource, Clone, Copy)]
pub struct MovementTuning {
    pub air_force: f32,
    pub ground_force: f32,
    pub jump_force: f32,
}

impl Default for MovementTuning {
    fn default() -> Self {
        Self {
            air_force: 900.,
            ground_force: 1500.,
            jump_force: 600.,
        }
    }
}

impl MovementTuning {
    fn horizontal_movement_force(&self, is_grounded: bool) -> f32 {
        if is_grounded {
            self.ground_force
        } else {
            self.air_force
        }
    }
}

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) -> () {
        app.init_resource::<MovementTuning>()
            .add_systems(FixedUpdate, move_player.before(apply_physics));
    }
}

pub(crate) fn move_player(
    controls: Res<Controls>,
    tuning: Res<MovementTuning>,
    mut query: Query<(&mut AnimationController, &mut AnimationState, &mut Physics), With<Player>>,
) {
    let Ok((mut animated, mut state, mut physics)) = query.single_mut() else {
        return;
    };

    let is_grounded = physics.is_grounded();
    state.is_jumping = !is_grounded;
    state.is_moving = physics.has_velocity();

    if controls.move_down() {
        // TODO: implement dropping down a platform
    }

    if controls.move_left() || controls.move_right() {
        let is_positive = controls.move_right();
        let direction_force = build_direction_force(&tuning, is_positive, is_grounded);
        animated.facing = Facing::from_direction(direction_force);
        physics.apply_force(direction_force);

        // Only update animation if not jumping
        if !state.is_jumping {
            animated.current_animation = AnimationType::Walk;
        }
    } else if !state.is_jumping {
        animated.current_animation = AnimationType::Walk;
    }

    if controls.jump() && is_grounded {
        animated.current_animation = AnimationType::Jump;
        physics.apply_impulse(build_jump_impulse(&tuning));
    }
}

fn build_jump_impulse(tuning: &MovementTuning) -> Vec2 {
    Vec2::new(0., tuning.jump_force)
}

fn build_direction_force(tuning: &MovementTuning, is_positive: bool, is_grounded: bool) -> Vec2 {
    let magnitude = tuning.horizontal_movement_force(is_grounded);
    let x = if is_positive { magnitude } else { -magnitude };

    Vec2::new(x, 0.)
}

#[cfg(test)]
mod test_movement {
    use bevy::time::TimeUpdateStrategy;

    use crate::physics::{Ground, PhysicsPlugin};

    use super::*;

    #[test]
    fn held_right_intent_moves_on_the_next_fixed_step() {
        let mut app = App::new();

        // ControlsPlugin stays off. capture_input would replace this intent from an empty keyboard.
        app.add_plugins((MinimalPlugins, MovementPlugin, PhysicsPlugin))
            .insert_resource(Ground::new(0.))
            .insert_resource(Controls::pressing_right())
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

        app.world_mut().spawn((
            AnimationController::default(),
            AnimationState::default(),
            Player,
            Transform::from_xyz(0.0, 100., 0.0),
            Physics::default(),
        ));

        // The first update only records the clock start, so FixedUpdate does not run.
        app.update();
        app.update();

        let air_force = app.world().resource::<MovementTuning>().air_force;
        let step = Time::<Fixed>::default().timestep().as_secs_f32();
        // From rest, one step of constant acceleration lands at a·h².
        let expected = air_force * step * step;

        let mut query = app.world_mut().query::<&Transform>();
        let x = query.single(app.world()).unwrap().translation.x;

        assert_eq!(x, expected);
    }
}
