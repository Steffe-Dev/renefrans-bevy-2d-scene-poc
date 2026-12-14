use bevy::prelude::*;

mod controls;
mod player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::hsl(333., 0.577, 0.62)))
        .init_resource::<controls::mapper::Controls>()
        .add_systems(Startup, setup)
        .add_systems(Update, controls::mapper::capture_input)
        .add_plugins(player::PlayerPlugin)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            viewport_origin: Vec2::ZERO,
            ..OrthographicProjection::default_2d()
        }),
    ));
}
