# Handoff: headless test pyramid

Written 2026-12-16 16:30 +02:00. Every claim below was true then and may have moved. Check `git status`, the branch, and the files before acting on it.

Branch `main` at `562af31`. Nothing from this session is committed. The working tree was already dirty with the physics-solver work before the pyramid landed, so `git diff` against `HEAD` mixes both. There is no PR.

## How to work

Read `AGENTS.md`, especially "One slice at a time, tests before the body." The developer implements each slice unless they explicitly ask for the implementation. Bevy in this repo is 0.20.1.

The older handoff, `docs/handoffs/16-12-26-physics-solver-and-fixed-step.md`, still holds for the solver, forces, impulses, `Ground`, and fixed-step arithmetic. Its "immediate next slice" (move input and movement onto `PreUpdate` / `FixedUpdate`) is already in the plugins. Do not retune the two-step displacement back to `28.125`.

The plan for this pyramid is `c:\Users\fstef\.cursor\plans\headless_test_pyramid_9d3a4aac.plan.md`. The code has landed. Read the files below instead of re-implementing that plan.

## What the tests watch

The library crate is named `game` (`Cargo.toml` `[lib]`, `src/lib.rs`). `src/main.rs` adds `DefaultPlugins`, `SimulationPlugin`, `MapPlugin`, and `CharactersPlugin`. `src/simulation.rs` adds `ControlsPlugin`, `MovementPlugin`, and `PhysicsPlugin`.

`MovementPlugin` in `src/characters/movement.rs` owns `MovementTuning` and registers `move_player` on `FixedUpdate` with `.before(apply_physics)`. `CharactersPlugin` no longer registers movement. The cross-schedule `.after(capture_input)` edge is gone. `PreUpdate` already runs before `FixedUpdate`.

`move_player`, `apply_physics`, and `capture_input` are `pub(crate)`. `tests/simulation.rs` is a separate crate. Naming `game::physics::apply_physics` there failed with E0603. `cargo test -- --exact` plus only the function name matches nothing, because the harness name includes the module path.

`cargo test` was green: 18 lib tests, 3 integration tests. Unregistering `apply_physics` in `PhysicsPlugin` failed `apply_physics_snaps_to_the_ground_resource` with velocity left at `(40, -10)`. That registration was put back.

## Decisions that are easy to undo by mistake

Headless tests may insert `Ground`, spawn a body, set `TimeUpdateStrategy`, and supply input. They add the plugin that registers a system. They do not call `add_systems` for `capture_input`, `move_player`, or `apply_physics`.

`MapPlugin` still inserts `Ground::new(PLAYER_BOTTOM)` and also starts procedural generation. Integration tests insert `Ground::new(0.)` and do not add `MapPlugin`. The height is scenario data.

`move_player` still queries `AnimationController` and `AnimationState`. `spawn_airborne_player` in `tests/simulation.rs` includes both. `spawn_player` does not add them until the character RON loads.

`Controls::pressing_right` is `#[cfg(test)]` on the library. Integration tests link the library built without `cfg(test)`, so they cannot call it. The in-crate test `held_right_intent_moves_on_the_next_fixed_step` inserts that value and adds `MovementPlugin` plus `PhysicsPlugin` only. `capture_input` would replace it from an empty keyboard.

`arrow_right_moves_across_two_fixed_steps` calls `ButtonInput::press` and does not add `InputPlugin`. `keyboard_input_system` clears `ButtonInput` every `PreUpdate` and refills it from `KeyboardInput` messages, so a manual `press` disappears once `InputPlugin` is in the app.

`keyboard_input_message_moves_across_two_fixed_steps` adds `InputPlugin` and `SimulationPlugin`, writes one `KeyboardInput` for `KeyCode::ArrowRight` after the priming update, and expects the same two-step displacement. `ControlsPlugin` orders `capture_input` with `.after(InputSystems)` and does not add `InputPlugin`. `DefaultPlugins` already provides it, and a unique plugin cannot be added twice.

The first `app.update()` only stores the clock start, so `FixedUpdate` runs zero times. `FixedTimesteps(n)` makes the next update run `FixedUpdate` n times. Default `h` is `1/64` s. From rest, n steps of constant acceleration land at `a·h²·n·(n+1)/2`. One step is `a·h²`. The ground-snap case starts at velocity `(40, -10)`, ungrounded, and expects `x = 40/64 = 0.625` after one step, with `y` clamped to the ground.

## Immediate next slice

Static versus kinetic friction, from the "After that" section of `docs/handoffs/16-12-26-physics-solver-and-fixed-step.md`. Still one flat floor, mass 1, and one kinetic friction clamp today. Give one slice at a time. For a new function, stop after the signature and the tests.

A played-session test (real `spawn_player`, `Ground` from `MapPlugin`, no hand-built animation components) is the top of the pyramid. It waits until spawn or the map is the work in front of you. It wants a narrower `move_player` query and a headless asset app.

## Suggested skills

Call the Skill tool for these before the matching work:

- `tdd` at `C:\Users\fstef\.agents\skills\tdd\SKILL.md` when the next slice is a new behaviour or a bugfix written test-first.
- `diagnosing-bugs` at `C:\Users\fstef\.agents\skills\diagnosing-bugs\SKILL.md` when a test or the running game fails and the cause is not already named in the handoffs.
