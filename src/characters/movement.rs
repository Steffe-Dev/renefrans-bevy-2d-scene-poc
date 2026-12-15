use bevy::prelude::*;

use crate::{
    characters::{
        Player,
        animation::{AnimationController, AnimationState, Facing},
        config::AnimationType,
    },
    controls::Controls,
    physics::{Force, Impulse, Physics},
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
        animated.facing = Facing::from_direction(direction_force.force);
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

fn build_jump_impulse() -> Impulse {
    Impulse {
        id: String::from("JUMP"),
        force: Vec2 { x: 0., y: 600. },
    }
}

fn build_direction_force(is_positive: bool, is_grounded: bool) -> Force {
    let magnitude = if !is_grounded { 900. } else { 1500. };
    let x = if is_positive { magnitude } else { -magnitude };
    let id = if is_positive { "RIGHT" } else { "LEFT" };

    Force {
        id: id.to_string(),
        force: Vec2 { x, y: 0. },
        force_timer: Timer::from_seconds(0.1, TimerMode::Once),
    }
}
