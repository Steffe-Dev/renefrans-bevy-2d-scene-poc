use bevy::prelude::*;

use crate::{
    map::generate::{PLAYER_BOTTOM, PLAYER_SIZE},
    player::physics::Physics,
};

mod movement;
mod physics;

#[derive(Component)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_player)
            .add_systems(Update, (movement::move_player, physics::apply_physics));
    }
}

fn build_player(mut commands: Commands) {
    commands.spawn((
        Sprite::from_color(Color::WHITE, PLAYER_SIZE),
        Player,
        Transform::from_xyz(100.0, PLAYER_BOTTOM, 0.0),
        Physics::default(),
    ));
}
