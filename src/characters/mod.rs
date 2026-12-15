mod animation;
mod config;
mod movement;
mod spawn;

use bevy::prelude::*;
use bevy_common_assets::ron::RonAssetPlugin;
use config::CharactersList;

use crate::physics::apply_physics::apply_physics;

#[derive(Component)]
pub struct Player;

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RonAssetPlugin::<CharactersList>::new(&["characters.ron"]))
            .init_resource::<spawn::CurrentCharacterIndex>()
            .add_systems(Startup, spawn::spawn_player)
            .add_systems(
                Update,
                (
                    spawn::initialise_player_character,
                    spawn::switch_character,
                    movement::move_player.before(apply_physics),
                    animation::animate_characters,
                    animation::update_animation_flags,
                ),
            );
    }
}
