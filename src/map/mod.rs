use bevy::prelude::*;

use bevy_procedural_tilemaps::prelude::*;

use crate::{map::generate::setup_generator, physics::Ground};

mod assets;
mod generate;
mod level;
mod models;
mod rules;
mod sockets;
mod tilemap;

pub use generate::{PLAYER_BOTTOM, map_pixel_dimensions};

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::hsl(333., 0.577, 0.62)))
            .insert_resource(Ground::new(PLAYER_BOTTOM))
            .add_plugins(ProcGenSimplePlugin::<Cartesian3D, Sprite>::default())
            .add_systems(Startup, (setup, setup_generator));
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        // Projection::Orthographic(OrthographicProjection {
        //     viewport_origin: Vec2::ZERO,
        //     ..OrthographicProjection::default_2d()
        // }),
    ));
}
