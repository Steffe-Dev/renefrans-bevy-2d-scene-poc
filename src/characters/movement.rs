use bevy::prelude::*;

use crate::{
    characters::{
        Player,
        animation::{AnimationController, AnimationState, Facing},
        config::AnimationType,
    },
    controls::Controls,
    physics::Physics,
};

pub fn move_player(
    controls: Res<Controls>,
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
        let direction_force = build_direction_force(is_positive, is_grounded);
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
        physics.apply_impulse(build_jump_impulse());
    }
}

fn build_jump_impulse() -> Vec2 {
    Vec2::new(0., 600.)
}

fn build_direction_force(is_positive: bool, is_grounded: bool) -> Vec2 {
    let magnitude = if !is_grounded { 900. } else { 1500. };
    let x = if is_positive { magnitude } else { -magnitude };

    Vec2::new(x, 0.)
}

#[cfg(test)]
mod test_movement {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use crate::physics::apply_physics::apply_physics;

    use super::*;

    #[test]
    fn right_input_reaches_the_solver_on_the_same_frame() {
        let mut app = App::new();

        app.add_plugins(MinimalPlugins)
            .insert_resource(Controls::pressing_right())
            // One second makes the displacement equal to the airborne force, 900.
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
            // move_player must push the force before apply_physics drains the list.
            // The plugins do not declare this order yet; chain() fixes it for this test only.
            .add_systems(Update, (move_player, apply_physics).chain());

        // Virtual time clamps one frame to 250ms. Without this, dt becomes 0.25 and x becomes 225.
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_max_delta(Duration::from_secs(1));

        app.world_mut().spawn((
            AnimationController::default(),
            AnimationState::default(),
            Player,
            Transform::from_xyz(0.0, 100., 0.0),
            Physics::default(),
        ));

        // The first update only records the clock's start, so dt stays 0 and this force is drained unused.
        app.update();
        // The second update steps with dt = 1. move_player pushes 900 again, and x moves by 900.
        app.update();

        let mut query = app.world_mut().query::<&Transform>();
        let x = query.single(app.world()).unwrap().translation.x;

        assert_eq!(x, 900.);
    }
}
