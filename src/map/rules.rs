use crate::map::assets::SpawnableAsset;
use crate::map::models::TerrainModelBuilder;
use crate::map::sockets::*;
use bevy_procedural_tilemaps::prelude::*;

pub fn build_world() -> (
    Vec<Vec<SpawnableAsset>>,
    ModelCollection<Cartesian3D>,
    SocketCollection,
) {
    let mut socket_collection = SocketCollection::new();
    let terrain_sockets = create_sockets(&mut socket_collection);

    let mut terrain_model_builder = TerrainModelBuilder::new();

    // Build base layer
    build_base_layer(
        &mut terrain_model_builder,
        &terrain_sockets,
        &mut socket_collection,
    );

    // Build platform layer
    build_platform_layer(
        &mut terrain_model_builder,
        &terrain_sockets,
        &mut socket_collection,
    );

    // // Build props layer
    // build_props_layer(
    //     &mut terrain_model_builder,
    //     &terrain_sockets,
    //     &mut socket_collection,
    // );

    let (assets, models) = terrain_model_builder.into_parts();

    (assets, models, socket_collection)
}

fn build_base_layer(
    terrain_model_builder: &mut TerrainModelBuilder,
    terrain_sockets: &TerrainSockets,
    socket_collection: &mut SocketCollection,
) {
    terrain_model_builder
        .create_model(
            SocketsCartesian3D::Simple {
                x_pos: terrain_sockets.base.material,   // right
                x_neg: terrain_sockets.base.material,   // left
                z_pos: terrain_sockets.base.layer_up,   // top
                z_neg: terrain_sockets.base.layer_down, // bottom
                y_pos: terrain_sockets.base.material,   // up
                y_neg: terrain_sockets.base.material,   // down
            },
            vec![SpawnableAsset::new("base")],
        )
        .with_weight(20.0_f32);

    socket_collection.add_connections(vec![(
        terrain_sockets.base.material,
        vec![terrain_sockets.base.material],
    )]);
}

pub fn build_platform_layer(
    terrain_model_builder: &mut TerrainModelBuilder,
    terrain_sockets: &TerrainSockets,
    socket_collection: &mut SocketCollection,
) {
    // Air. Fills every cell that is not part of a strip.
    terrain_model_builder.create_model(
        SocketsCartesian3D::Multiple {
            x_pos: vec![terrain_sockets.void],
            x_neg: vec![terrain_sockets.void],
            z_pos: vec![
                terrain_sockets.platform.layer_up,
                terrain_sockets.platform.ground_up,
            ],
            z_neg: vec![terrain_sockets.platform.layer_down],
            y_pos: vec![terrain_sockets.void],
            y_neg: vec![terrain_sockets.void],
        },
        Vec::new(),
    );

    // Middle of a strip: continues left and right, air above and below.
    const PLATFORM_WEIGHT: f32 = 0.02;
    terrain_model_builder
        .create_model(
            SocketsCartesian3D::Simple {
                x_pos: terrain_sockets.platform.material,
                x_neg: terrain_sockets.platform.material,
                z_pos: terrain_sockets.platform.layer_up,
                z_neg: terrain_sockets.platform.layer_down,
                y_pos: terrain_sockets.platform.platform_and_void,
                y_neg: terrain_sockets.platform.platform_and_void,
            },
            vec![SpawnableAsset::new("platform")],
        )
        .with_weight(10. * PLATFORM_WEIGHT);

    // Right end of a strip. Rot180 below turns it into the left end.
    let platform_side = SocketsCartesian3D::Simple {
        x_pos: terrain_sockets.platform.void_and_platform,
        x_neg: terrain_sockets.platform.material,
        z_pos: terrain_sockets.platform.layer_up,
        z_neg: terrain_sockets.platform.layer_down,
        y_pos: terrain_sockets.platform.platform_and_void,
        y_neg: terrain_sockets.platform.platform_and_void,
    }
    .to_template()
    .with_weight(PLATFORM_WEIGHT);

    // Create rotated versions of side edges
    terrain_model_builder
        .create_model(platform_side.clone(), vec![SpawnableAsset::new("platform")]);
    terrain_model_builder.create_model(
        platform_side.rotated(ModelRotation::Rot180, Direction::ZForward),
        vec![SpawnableAsset::new("platform")],
    );

    // `material` extends a strip sideways. Ends (`void_and_platform`) and the
    // top and bottom (`platform_and_void`) only meet air, so strips stay one
    // tile tall and cannot fuse with the next strip.
    socket_collection.add_connections(vec![
        (terrain_sockets.void, vec![terrain_sockets.void]),
        (
            terrain_sockets.platform.material,
            vec![terrain_sockets.platform.material],
        ),
        (
            terrain_sockets.platform.void_and_platform,
            vec![terrain_sockets.void],
        ),
        (
            terrain_sockets.platform.platform_and_void,
            vec![terrain_sockets.void],
        ),
    ]);

    // Connect platform layer to base layer
    socket_collection.add_rotated_connection(
        terrain_sockets.base.layer_up,
        vec![terrain_sockets.platform.layer_down],
    );
}

// pub fn build_props_layer(
//     terrain_model_builder: &mut TerrainModelBuilder,
//     terrain_sockets: &TerrainSockets,
//     socket_collection: &mut SocketCollection,
// ) {
//     // Void model - represents areas where no props exist
//     terrain_model_builder.create_model(
//         SocketsCartesian3D::Multiple {
//             x_pos: vec![terrain_sockets.void],
//             x_neg: vec![terrain_sockets.void],
//             z_pos: vec![terrain_sockets.props.layer_up],
//             z_neg: vec![terrain_sockets.props.layer_down],
//             y_pos: vec![terrain_sockets.void],
//             y_neg: vec![terrain_sockets.void],
//         },
//         Vec::new(),
//     );

//     // Weight constants for different prop types
//     const PROPS_WEIGHT: f32 = 0.025;
//     const ROCKS_WEIGHT: f32 = 0.008;
//     const PLANTS_WEIGHT: f32 = 0.025;
//     const STUMPS_WEIGHT: f32 = 0.012;

//     // Base prop template - single tile props
//     let prop = SocketsCartesian3D::Simple {
//         x_pos: terrain_sockets.void,
//         x_neg: terrain_sockets.void,
//         z_pos: terrain_sockets.props.layer_up,
//         z_neg: terrain_sockets.props.props_down,
//         y_pos: terrain_sockets.void,
//         y_neg: terrain_sockets.void,
//     }
//     .to_template()
//     .with_weight(PROPS_WEIGHT);

//     // Create different prop types with different weights
//     let plant_prop = prop.clone().with_weight(PLANTS_WEIGHT);
//     let stump_prop = prop.clone().with_weight(STUMPS_WEIGHT);
//     let rock_prop = prop.clone().with_weight(ROCKS_WEIGHT);

//     // Small tree (2 tiles high)
//     terrain_model_builder.create_model(
//         plant_prop.clone(),
//         vec![
//             SpawnableAsset::new("small_tree_bottom"),
//             SpawnableAsset::new("small_tree_top").with_grid_offset(GridDelta::new(0, 1, 0)),
//         ],
//     );

//     // Big tree 1 (2x2 tiles)
//     terrain_model_builder
//         .create_model(
//             SocketsCartesian3D::Simple {
//                 x_pos: terrain_sockets.props.big_tree_1_base,
//                 x_neg: terrain_sockets.void,
//                 z_pos: terrain_sockets.props.layer_up,
//                 z_neg: terrain_sockets.props.props_down,
//                 y_pos: terrain_sockets.void,
//                 y_neg: terrain_sockets.void,
//             },
//             vec![
//                 SpawnableAsset::new("big_tree_1_bl"),
//                 SpawnableAsset::new("big_tree_1_tl").with_grid_offset(GridDelta::new(0, 1, 0)),
//             ],
//         )
//         .with_weight(PROPS_WEIGHT);

//     terrain_model_builder
//         .create_model(
//             SocketsCartesian3D::Simple {
//                 x_pos: terrain_sockets.void,
//                 x_neg: terrain_sockets.props.big_tree_1_base,
//                 z_pos: terrain_sockets.props.layer_up,
//                 z_neg: terrain_sockets.props.props_down,
//                 y_pos: terrain_sockets.void,
//                 y_neg: terrain_sockets.void,
//             },
//             vec![
//                 SpawnableAsset::new("big_tree_1_br"),
//                 SpawnableAsset::new("big_tree_1_tr").with_grid_offset(GridDelta::new(0, 1, 0)),
//             ],
//         )
//         .with_weight(PROPS_WEIGHT);

//     // Big tree 2 (2x2 tiles)
//     terrain_model_builder
//         .create_model(
//             SocketsCartesian3D::Simple {
//                 x_pos: terrain_sockets.props.big_tree_2_base,
//                 x_neg: terrain_sockets.void,
//                 z_pos: terrain_sockets.props.layer_up,
//                 z_neg: terrain_sockets.props.props_down,
//                 y_pos: terrain_sockets.void,
//                 y_neg: terrain_sockets.void,
//             },
//             vec![
//                 SpawnableAsset::new("big_tree_2_bl"),
//                 SpawnableAsset::new("big_tree_2_tl").with_grid_offset(GridDelta::new(0, 1, 0)),
//             ],
//         )
//         .with_weight(PROPS_WEIGHT);

//     terrain_model_builder
//         .create_model(
//             SocketsCartesian3D::Simple {
//                 x_pos: terrain_sockets.void,
//                 x_neg: terrain_sockets.props.big_tree_2_base,
//                 z_pos: terrain_sockets.props.layer_up,
//                 z_neg: terrain_sockets.props.props_down,
//                 y_pos: terrain_sockets.void,
//                 y_neg: terrain_sockets.void,
//             },
//             vec![
//                 SpawnableAsset::new("big_tree_2_br"),
//                 SpawnableAsset::new("big_tree_2_tr").with_grid_offset(GridDelta::new(0, 1, 0)),
//             ],
//         )
//         .with_weight(PROPS_WEIGHT);

//     // Tree stumps
//     terrain_model_builder.create_model(
//         stump_prop.clone(),
//         vec![SpawnableAsset::new("tree_stump_1")],
//     );
//     terrain_model_builder.create_model(
//         stump_prop.clone(),
//         vec![SpawnableAsset::new("tree_stump_2")],
//     );
//     terrain_model_builder.create_model(
//         stump_prop.clone(),
//         vec![SpawnableAsset::new("tree_stump_3")],
//     );

//     // Rocks
//     terrain_model_builder.create_model(rock_prop.clone(), vec![SpawnableAsset::new("rock_1")]);
//     terrain_model_builder.create_model(rock_prop.clone(), vec![SpawnableAsset::new("rock_2")]);
//     terrain_model_builder.create_model(rock_prop.clone(), vec![SpawnableAsset::new("rock_3")]);
//     terrain_model_builder.create_model(rock_prop.clone(), vec![SpawnableAsset::new("rock_4")]);

//     // Plants
//     terrain_model_builder.create_model(plant_prop.clone(), vec![SpawnableAsset::new("plant_1")]);
//     terrain_model_builder.create_model(plant_prop.clone(), vec![SpawnableAsset::new("plant_2")]);
//     terrain_model_builder.create_model(plant_prop.clone(), vec![SpawnableAsset::new("plant_3")]);
//     terrain_model_builder.create_model(plant_prop.clone(), vec![SpawnableAsset::new("plant_4")]);

//     // Add connection rules
//     socket_collection.add_connections(vec![
//         (
//             terrain_sockets.props.big_tree_1_base,
//             vec![terrain_sockets.props.big_tree_1_base],
//         ),
//         (
//             terrain_sockets.props.big_tree_2_base,
//             vec![terrain_sockets.props.big_tree_2_base],
//         ),
//     ]);

//     // Connect props to water layer
//     socket_collection
//         .add_rotated_connection(
//             terrain_sockets.water.layer_up,
//             vec![terrain_sockets.props.layer_down],
//         )
//         .add_rotated_connection(
//             terrain_sockets.props.props_down,
//             vec![terrain_sockets.water.ground_up],
//         );
// }
