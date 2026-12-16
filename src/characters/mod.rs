mod animation;
mod config;
mod movement;
mod spawn;

use bevy::prelude::*;
use bevy_common_assets::ron::RonAssetPlugin;
use config::CharactersList;

pub use animation::{AnimationController, AnimationState};
pub(crate) use movement::MovementPlugin;
pub use movement::MovementTuning;

#[derive(Component)]
pub struct Player;

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) -> () {
        app.add_plugins((
            RonAssetPlugin::<CharactersList>::new(&["characters.ron"]),
            animation::AnimationPlugin,
        ))
        .init_resource::<spawn::CurrentCharacterIndex>()
        .add_systems(Startup, spawn::spawn_player)
        .add_systems(
            Update,
            (
                spawn::initialise_player_character.before(animation::sync_animation_to_body),
                spawn::switch_character,
            ),
        );
    }
}
