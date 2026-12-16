use bevy::{
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    time::TimeUpdateStrategy,
};

use game::{
    SimulationPlugin,
    characters::{AnimationController, AnimationState, MovementTuning, Player},
    physics::{Ground, Physics, PhysicsPlugin},
};

#[test]
fn apply_physics_snaps_to_the_ground_resource() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PhysicsPlugin))
        .insert_resource(Ground::new(0.))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    app.world_mut().spawn((
        Transform::from_xyz(0., -5., 4.),
        Physics::new(Vec2::new(40., -10.), false),
    ));

    // The first update only records the clock start, so FixedUpdate does not run.
    app.update();
    app.update();

    let mut query = app.world_mut().query::<(&Physics, &Transform)>();
    let (physics, transform) = query.single(app.world()).unwrap();

    // One fixed step is h = 1/64 s. No horizontal force, and friction waits until the body
    // was already grounded, so x moves by the starting vx: 40 * h = 0.625.
    // The step carries y further below the floor, then the solver clamps it.
    let step = Time::<Fixed>::default().timestep().as_secs_f32();
    let expected_x = 40. * step;

    assert_eq!(expected_x, 0.625);
    assert_eq!(physics.velocity(), Vec2::new(40., 0.));
    assert_eq!(physics.is_grounded(), true);
    assert_eq!(transform.translation, Vec3::new(expected_x, 0., 4.));
}

#[test]
fn arrow_right_moves_across_two_fixed_steps() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, SimulationPlugin))
        .insert_resource(Ground::new(0.))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(2));

    spawn_airborne_player(&mut app);

    // The first update only records the clock start, so FixedUpdate does not run.
    app.update();

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ArrowRight);

    app.update();

    let air_force = app.world().resource::<MovementTuning>().air_force;
    assert_eq!(
        translation_x(&mut app),
        displacement_from_rest(air_force, 2.)
    );
}

#[test]
fn space_press_jumps_after_a_frame_with_no_fixed_step() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, SimulationPlugin))
        .insert_resource(Ground::new(0.))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    spawn_grounded_player(&mut app);

    // The first update only records the clock start, so FixedUpdate does not run.
    app.update();

    app.world_mut()
        .write_message(space_press())
        .expect("InputPlugin registers KeyboardInput");

    // Delta is one timestep times 0, so the press is sampled and FixedUpdate still does not run.
    app.update();
    assert_eq!(translation_y(&mut app), 0.);

    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    app.update();

    let jump_force = app.world().resource::<MovementTuning>().jump_force;
    let step = Time::<Fixed>::default().timestep().as_secs_f32();
    // Already grounded, and the net vertical force is gravity (<= 0), so the solver zeroes
    // vertical velocity, then adds the jump impulse, then integrates that velocity for one
    // step. Displacement is jump_force * h. With the default tuning, 600 * (1/64) = 9.375.
    let expected_y = jump_force * step;

    let velocity = {
        let mut query = app.world_mut().query::<&Physics>();
        query.single(app.world()).unwrap().velocity()
    };

    assert_eq!(velocity, Vec2::new(0., jump_force));
    assert_eq!(translation_y(&mut app), expected_y);
}

#[test]
fn keyboard_input_message_moves_across_two_fixed_steps() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, SimulationPlugin))
        .insert_resource(Ground::new(0.))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(2));

    spawn_airborne_player(&mut app);

    // The first update only records the clock start, so FixedUpdate does not run.
    app.update();

    app.world_mut()
        .write_message(right_arrow_press())
        .expect("InputPlugin registers KeyboardInput");

    app.update();

    let air_force = app.world().resource::<MovementTuning>().air_force;
    assert_eq!(
        translation_x(&mut app),
        displacement_from_rest(air_force, 2.)
    );
}

fn spawn_airborne_player(app: &mut App) -> () {
    app.world_mut().spawn((
        AnimationController::default(),
        AnimationState::default(),
        Player,
        Transform::from_xyz(0., 100., 0.),
        Physics::default(),
    ));
}

fn spawn_grounded_player(app: &mut App) -> () {
    app.world_mut().spawn((
        AnimationController::default(),
        AnimationState::default(),
        Player,
        Transform::from_xyz(0., 0., 0.),
        Physics::new(Vec2::ZERO, true),
    ));
}

fn translation_x(app: &mut App) -> f32 {
    let mut query = app.world_mut().query::<&Transform>();
    query.single(app.world()).unwrap().translation.x
}

fn translation_y(app: &mut App) -> f32 {
    let mut query = app.world_mut().query::<&Transform>();
    query.single(app.world()).unwrap().translation.y
}

/// From rest, `steps` fixed steps of constant acceleration land at `a·h²·n·(n+1)/2`.
fn displacement_from_rest(acceleration: f32, steps: f32) -> f32 {
    let step = Time::<Fixed>::default().timestep().as_secs_f32();
    acceleration * step * step * steps * (steps + 1.) / 2.
}

fn space_press() -> KeyboardInput {
    KeyboardInput {
        key_code: KeyCode::Space,
        logical_key: Key::Space,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

fn right_arrow_press() -> KeyboardInput {
    KeyboardInput {
        key_code: KeyCode::ArrowRight,
        logical_key: Key::ArrowRight,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}
