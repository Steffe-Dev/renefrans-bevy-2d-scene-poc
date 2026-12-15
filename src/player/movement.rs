use bevy::prelude::*;

use crate::{
    controls::Controls,
    player::{
        Player,
        physics::{Force, Physics},
    },
};

pub fn move_player(controls: Res<Controls>, mut query: Query<&mut Physics, With<Player>>) {
    let Ok(mut physics) = query.single_mut() else {
        return;
    };

    let is_grounded = physics.is_grounded();
    if controls.move_down() {
        // TODO: implement dropping down a platform
    } else if controls.move_left() {
        physics.apply_force(build_direction_force(false, is_grounded));
    } else if controls.move_right() {
        physics.apply_force(build_direction_force(true, is_grounded));
    }

    if controls.jump() && is_grounded {
        physics.apply_force(build_jump_force());
    }
}

fn build_jump_force() -> Force {
    Force {
        id: String::from("JUMP"),
        force: Vec2 { x: 0., y: 3000. },
        force_timer: Timer::from_seconds(0.2, TimerMode::Once),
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
