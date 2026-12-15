use bevy::{prelude::*, window::WindowResolution};

mod controls;
mod map;
mod player;

use crate::map::generate::map_pixel_dimensions;

fn main() {
    let map_size = map_pixel_dimensions();

    App::new()
        .add_plugins((
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: "src/assets".into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(map_size.x as u32, map_size.y as u32),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                }),
            player::PlayerPlugin,
            map::MapPlugin,
            controls::ControlsPlugin,
        ))
        .run();
}
