use bevy::prelude::*;

use crate::player::movement::Velocity;

mod movement;

#[derive(Component)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_player)
            .add_systems(Update, movement::move_player);
    }
}

fn build_player(mut commands: Commands) {
    commands.spawn((
        Sprite::from_color(Color::WHITE, Vec2::new(100., 100.)),
        Player,
        Transform::from_xyz(100.0, 50., 0.0),
        Velocity::default(),
    ));
}
