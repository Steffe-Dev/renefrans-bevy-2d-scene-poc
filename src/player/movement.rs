use bevy::prelude::*;

use crate::{controls::mapper::Controls, player::Player};

const MAX_VELOCITY: f32 = 200.;
const JUMP_FORCE: Vec2 = Vec2 { x: 0., y: 2000. };
const MOVEMENT_FORCE_RIGHT: Vec2 = Vec2 { x: 10., y: 0. };
const MOVEMENT_FORCE_LEFT: Vec2 = Vec2 { x: -10., y: 0. };
const GRAVITY: Vec2 = Vec2 { x: 0., y: -20. };

#[derive(Component, Default)]
pub struct Velocity(Vec2);

pub fn move_player(
    controls: Res<Controls>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let Ok((mut transform, mut velocity)) = query.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    let mut f_net = GRAVITY;

    if controls.move_down() {
        // TODO: implement dropping down a platform
    }
    if controls.move_left() {
        f_net += MOVEMENT_FORCE_LEFT;
    }
    if controls.move_right() {
        f_net += MOVEMENT_FORCE_RIGHT;
    }

    if controls.jump() {
        println!("Here");
        f_net += JUMP_FORCE;
    }

    // 1. Calculate acceleration (F = ma). Assume m = 1 for now.
    let acceleration = f_net;

    // 2. Update velocity
    velocity.0 += acceleration * dt;

    // 3. Clamp velocity magnitude
    velocity.0 = velocity.0.clamp_length_max(MAX_VELOCITY);

    // 4. Update position
    transform.translation.x += velocity.0.x * dt;
    transform.translation.y += velocity.0.y * dt;

    // TODO: Hard-coded sprite size, find a better way
    if transform.translation.y < 50. {
        transform.translation.y = 50.;
    }

    // println!("{:?}", transform.translation);
}
