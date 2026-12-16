use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::characters::{
    Player,
    config::{AnimationPlayback, AnimationType, CharacterEntry},
};
use crate::controls::Controls;
use crate::physics::Physics;

// Default animation timing (10 FPS = 0.1 seconds per frame)
pub const DEFAULT_ANIMATION_FRAME_TIME: f32 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Facing {
    Left,
    Right,
}

impl Facing {
    // Convert a velocity vector into a discrete direction
    pub fn from_direction(direction: Vec2) -> Self {
        if direction.x > 0.0 {
            Facing::Right
        } else {
            Facing::Left
        }
    }

    // Helper to map direction to row offset (0, 1, 2, 3)
    fn direction_index(self) -> usize {
        match self {
            Facing::Left => 1,
            Facing::Right => 3,
        }
    }
}

#[derive(Component)]
pub struct AnimationController {
    pub current_animation: AnimationType,
    pub facing: Facing,
}

impl Default for AnimationController {
    fn default() -> Self {
        Self {
            current_animation: AnimationType::Walk,
            facing: Facing::Right,
        }
    }
}

impl AnimationController {
    pub fn get_clip(&self, config: &CharacterEntry) -> Option<AnimationClip> {
        // 1. Get the defintion (e.g. "Walk" data)
        let def = config.animations.get(&self.current_animation)?;

        // 2. Calculate the actual row based on facing direction
        let row = if def.directional {
            def.start_row + self.facing.direction_index()
        } else {
            def.start_row
        };

        // 3. Create the clip
        Some(AnimationClip::new(
            row,
            def.frame_count,
            config.atlas_columns,
        ))
    }
}

#[derive(Component, Default)]
pub struct AnimationState {
    pub is_moving: bool,
    pub was_moving: bool,
    pub is_jumping: bool,
    pub was_jumping: bool,
}

#[derive(Component, Deref, DerefMut)]
pub struct AnimationTimer(pub Timer);

#[derive(Clone, Copy)]
pub struct AnimationClip {
    first: usize,
    last: usize,
}

impl AnimationClip {
    pub fn new(row: usize, frame_count: usize, atlas_columns: usize) -> Self {
        let first = row * atlas_columns;
        Self {
            first,
            last: first + frame_count - 1,
        }
    }

    pub fn start(self) -> usize {
        self.first
    }

    pub fn last(self) -> usize {
        self.last
    }

    // Check if a frame index belongs to this clip
    pub fn contains(self, index: usize) -> bool {
        (self.first..=self.last).contains(&index)
    }

    // Calculate the next frame, looping back to the start if needed
    pub fn next(self, index: usize, should_loop: bool) -> usize {
        if index >= self.last {
            if should_loop { self.first } else { self.last }
        } else {
            index + 1
        }
    }
}

// Generic animation system - works for ALL entities
pub fn animate_characters(
    time: Res<Time>,
    mut query: Query<(
        &AnimationController,
        &AnimationState,
        &mut AnimationTimer,
        &mut Sprite,
        &CharacterEntry,
    )>,
) {
    for (animated, state, mut timer, mut sprite, config) in query.iter_mut() {
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };

        // Get the correct clip for current state/facing
        let Some(clip) = animated.get_clip(config) else {
            continue;
        };

        // Get timing info
        let Some(anim_def) = config.animations.get(&animated.current_animation) else {
            continue;
        };

        // Safety: If we somehow ended up on a frame outside our clip, reset.
        if !clip.contains(atlas.index) {
            atlas.index = clip.start();
            timer.0.reset();
        }

        // Detect state changes
        let just_started_moving = state.is_moving && !state.was_moving;
        let just_stopped_moving = !state.is_moving && state.was_moving;
        let just_started_jumping = state.is_jumping && !state.was_jumping;
        let just_stopped_jumping = !state.is_jumping && state.was_jumping;

        let should_animate =
            state.is_jumping || state.is_moving || anim_def.playback == AnimationPlayback::Once;
        let animation_changed = just_started_moving
            || just_started_jumping
            || just_stopped_jumping
            || just_stopped_moving;

        if animation_changed {
            // Reset animation
            atlas.index = clip.start();
            timer
                .0
                .set_duration(std::time::Duration::from_secs_f32(anim_def.frame_time));
            timer.0.reset();
        } else if should_animate {
            // Advance animation
            timer.tick(time.delta());
            if timer.just_finished() {
                atlas.index = clip.next(atlas.index, anim_def.playback == AnimationPlayback::Loop);
            }
        } else if anim_def.playback == AnimationPlayback::Loop {
            // When idle (not moving or jumping), stay on frame 0
            if atlas.index != clip.start() {
                atlas.index = clip.start();
            }
        }
    }
}

pub(crate) struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) -> () {
        app.add_systems(
            Update,
            (
                sync_animation_to_body,
                animate_characters,
                update_animation_flags,
            )
                .chain(),
        );
    }
}

/// Reads the body after `FixedUpdate` and writes the pose `animate_characters` draws.
pub(crate) fn sync_animation_to_body(
    controls: Res<Controls>,
    mut query: Query<(&mut AnimationController, &mut AnimationState, &Physics), With<Player>>,
) -> () {
    let Ok((mut animation, mut state, physics)) = query.single_mut() else {
        return;
    };

    state.is_jumping = !physics.is_grounded();
    state.is_moving = physics.has_velocity();

    // TODO: Refactor, this is messy
    let facing_direction = if controls.move_right() {
        1.
    } else if controls.move_left() {
        -1.
    } else {
        0.
    };
    if facing_direction != 0. {
        animation.facing = Facing::from_direction(Vec2::new(facing_direction, 0.));
    }

    animation.current_animation = if state.is_jumping || controls.jump() {
        AnimationType::Jump
    } else {
        AnimationType::Walk
    };
}

// Helper to update "was_moving" flags at the end of the frame
pub fn update_animation_flags(mut query: Query<&mut AnimationState>) {
    for mut state in query.iter_mut() {
        state.was_moving = state.is_moving;
        state.was_jumping = state.is_jumping;
    }
}

#[cfg(test)]
mod test_sync_animation {
    use bevy::prelude::*;

    use crate::{characters::Player, controls::Controls, physics::Physics};

    use super::{AnimationController, AnimationPlugin, AnimationState, AnimationType, Facing};

    #[derive(Debug, PartialEq)]
    struct Pose {
        animation: AnimationType,
        facing: Facing,
        is_moving: bool,
        is_jumping: bool,
    }

    fn pose_after_one_update(
        controls: Controls,
        physics: Physics,
        animated: AnimationController,
        state: AnimationState,
    ) -> Pose {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AnimationPlugin))
            .insert_resource(controls);
        app.world_mut().spawn((Player, physics, animated, state));

        // Update runs on this call, which is where the pose system lives.
        app.update();

        let mut query = app
            .world_mut()
            .query::<(&AnimationController, &AnimationState)>();
        let (animated, state) = query.single(app.world()).unwrap();
        Pose {
            animation: animated.current_animation,
            facing: animated.facing,
            is_moving: state.is_moving,
            is_jumping: state.is_jumping,
        }
    }

    #[test]
    fn held_left_on_an_airborne_body_faces_left_and_selects_jump() {
        // Seed is Walk / Right / still. The body is airborne with speed, and left is held.
        let pose = pose_after_one_update(
            Controls::pressing_left(),
            Physics::new(Vec2::new(10., 0.), false),
            AnimationController::default(),
            AnimationState::default(),
        );

        assert_eq!(
            pose,
            Pose {
                animation: AnimationType::Jump,
                facing: Facing::Left,
                is_moving: true,
                is_jumping: true,
            }
        );
    }

    #[test]
    fn grounded_idle_returns_to_walk_and_keeps_facing() {
        // Seed is a stale jump pose. Nothing is held, and the body is at rest on the ground.
        let pose = pose_after_one_update(
            Controls::default(),
            Physics::new(Vec2::ZERO, true),
            AnimationController {
                current_animation: AnimationType::Jump,
                facing: Facing::Right,
            },
            AnimationState {
                is_moving: true,
                is_jumping: true,
                ..AnimationState::default()
            },
        );

        assert_eq!(
            pose,
            Pose {
                animation: AnimationType::Walk,
                facing: Facing::Right,
                is_moving: false,
                is_jumping: false,
            }
        );
    }

    #[test]
    fn both_directions_held_faces_right() {
        // Seed faces left. Right wins when both are held, matching the positive force.
        let pose = pose_after_one_update(
            Controls::pressing_both_directions(),
            Physics::new(Vec2::ZERO, true),
            AnimationController {
                current_animation: AnimationType::Walk,
                facing: Facing::Left,
            },
            AnimationState::default(),
        );

        assert_eq!(
            pose,
            Pose {
                animation: AnimationType::Walk,
                facing: Facing::Right,
                is_moving: false,
                is_jumping: false,
            }
        );
    }

    #[test]
    fn held_jump_on_the_ground_selects_the_jump_clip() {
        // Still grounded, so is_jumping stays false. The held button selects the Jump clip.
        let pose = pose_after_one_update(
            Controls::holding_jump(),
            Physics::new(Vec2::ZERO, true),
            AnimationController::default(),
            AnimationState::default(),
        );

        assert_eq!(
            pose,
            Pose {
                animation: AnimationType::Jump,
                facing: Facing::Right,
                is_moving: false,
                is_jumping: false,
            }
        );
    }
}

#[cfg(test)]
mod test_playback {
    use std::{collections::HashMap, time::Duration};

    use bevy::{prelude::*, time::TimeUpdateStrategy};

    use crate::{
        characters::config::{
            AnimationDefinition, AnimationPlayback, AnimationType, CharacterEntry,
        },
        controls::Controls,
    };

    use super::{AnimationController, AnimationPlugin, AnimationState, AnimationTimer, Facing};

    /// Row 0, 3 columns, 3 frames. The frames are 0, 1, and 2.
    /// One step is `FRAME`, equal to the timer duration, so each step advances one frame.
    fn index_after(playback: AnimationPlayback, start: usize, moving: bool, steps: u32) -> usize {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AnimationPlugin))
            .insert_resource(Controls::default())
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));

        app.world_mut().spawn((
            AnimationController {
                current_animation: AnimationType::Walk,
                facing: Facing::Right,
            },
            AnimationState {
                is_moving: moving,
                was_moving: moving,
                ..AnimationState::default()
            },
            AnimationTimer(Timer::new(FRAME, TimerMode::Repeating)),
            Sprite::from_atlas_image(
                Handle::default(),
                TextureAtlas {
                    layout: Handle::default(),
                    index: start,
                },
            ),
            character(playback),
        ));

        // The first update only stores the clock start, so the timer does not advance.
        app.update();
        for _ in 0..steps {
            app.update();
        }

        let mut query = app.world_mut().query::<&Sprite>();
        query
            .single(app.world())
            .unwrap()
            .texture_atlas
            .as_ref()
            .unwrap()
            .index
    }

    const FRAME: Duration = Duration::from_millis(100);

    fn character(playback: AnimationPlayback) -> CharacterEntry {
        CharacterEntry {
            name: "test".into(),
            texture_path: String::new(),
            tile_size: 16,
            atlas_columns: 3,
            animations: HashMap::from([(
                AnimationType::Walk,
                AnimationDefinition {
                    start_row: 0,
                    frame_count: 3,
                    frame_time: 0.1,
                    directional: false,
                    playback,
                },
            )]),
        }
    }

    #[test]
    fn looping_clip_advances_and_wraps() {
        // Two steps of 0.1s reach frame 2. The third wraps to frame 0.
        assert_eq!(index_after(AnimationPlayback::Loop, 0, true, 2), 2);
        assert_eq!(index_after(AnimationPlayback::Loop, 0, true, 3), 0);
    }

    #[test]
    fn looping_clip_idles_on_the_first_frame() {
        assert_eq!(index_after(AnimationPlayback::Loop, 2, false, 0), 0);
    }

    #[test]
    fn one_shot_holds_the_last_frame() {
        // The third step wraps a loop back to frame 0. A one-shot stays on frame 2.
        assert_eq!(index_after(AnimationPlayback::Once, 0, true, 3), 2);
    }

    #[test]
    fn one_shot_advances_while_idle_and_then_holds() {
        // Idle must not snap a one-shot back to frame 0. From frame 1, one step reaches
        // the last frame, and the next step stays there.
        assert_eq!(index_after(AnimationPlayback::Once, 1, false, 1), 2);
        assert_eq!(index_after(AnimationPlayback::Once, 1, false, 2), 2);
    }

    #[test]
    fn an_index_outside_the_clip_resets_to_the_first_frame() {
        // Frame 5 is outside 0, 1, 2. Delta on the priming update is 0, so the reset does not
        // also advance.
        assert_eq!(index_after(AnimationPlayback::Loop, 5, true, 0), 0);
    }
}
