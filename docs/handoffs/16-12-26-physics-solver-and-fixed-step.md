# Handoff: physics solver, then the fixed step

The older handoff, `docs/handoffs/15-12-26-physics-engine-improvements.md`, still describes the developer and the learning goals. Its description of the physics code is stale. Read the code for the current shape. Read `AGENTS.md`, especially "One slice at a time, tests before the body."

Bevy in this repo is 0.20.1. Do not trust APIs from older Bevy versions.

## How to work

The developer implements each slice. Give one slice at a time. For a new function, stop after the signature and the tests, with the arithmetic shown, and wait until those tests are accepted before writing the body. Review tests against the rules. A compiling test can still encode the wrong expectation.

Do not rewrite the solver, merge the utility modules, or introduce a collision-shape model unless that is the slice being discussed.

## Decisions that are easy to undo by mistake

Forces and impulses are `Vec<Vec2>`. `take_net_force` adds gravity and drains the force list. `drain_impulse_into_total` drains impulses. Both contribute to exactly one step. There are no string ids and no force timers. Gameplay re-applies a held direction every time `move_player` runs.

`step_vertical` cancels a non-positive net vertical force when already grounded, then adds the vertical impulse, then integrates position with the updated velocity, then calls `resolve_ground`. The impulse has to come after the cancel or a jump is erased on the ground. Friction uses the grounded flag from before that step, so the landing frame does not get friction and the jump frame still does.

`Ground` is a physics resource. `MapPlugin` inserts `Ground::new(PLAYER_BOTTOM)`. Spawn still uses `PLAYER_BOTTOM` as the sprite's start height. The physics crate must not import the map.

`MovementTuning` is gameplay. The solver only sees the resulting `Vec2`. At mass 1, `air_force` and `ground_force` are accelerations, and `jump_force` is an impulse (a change in velocity). The field name says force.

Plugin roots re-export the names other plugins may use (`Controls`, `capture_input`, `apply_physics`, `Physics`, `Ground`). Do not mark a whole module `pub(crate)` just so another plugin can name one function. Characters may name controls and physics. Controls must not name characters.

`move_player` is ordered `.after(capture_input).before(apply_physics)`. All three systems are still in `Update`.

## Bevy time, already paid for

The first `app.update()` only stores the clock start. `Time::delta_secs()` stays `0`, and a drained force does nothing. Virtual time clamps one frame to 250ms unless `Time<Virtual>::set_max_delta` is raised. The movement tests that expect a one-second step depend on both facts.

From rest, one semi-implicit step moves the body by `a·h²`, not by `a·h`. After `n` fixed steps of constant `a` and step `h`, the position is `a·h²·n·(n+1)/2`. For the default 64 Hz step, two steps at `air_force` 900 land at about `0.659`, not at `28.125`. `28.125` is the velocity after those two steps. `apply_physics_fixed_step` now uses the position formula. Confirm that test is green before changing plugins.

## Immediate next slice

Make the game use the schedule that `apply_physics_fixed_step` already builds:

- `capture_input` in `PreUpdate`.
- `move_player` and `apply_physics` in `FixedUpdate`, with movement still before physics.

`FixedUpdate` runs after `PreUpdate` and before `Update`, zero or more times per frame. While it runs, `Time::delta()` is the fixed timestep. The default is 64 Hz (`15625` µs), which is exact as an `f32`.

Both movement and physics have to be inside `FixedUpdate`. A frame can run two physics steps. The first `take_net_force` empties the list, so a force pushed once from `Update` is missing on the second step.

Once `capture_input` is in `PreUpdate`, the schedule already runs it before `FixedUpdate`. Check whether `.after(capture_input)` is still legal across schedules. If Bevy rejects it, delete that edge. Keep `.before(apply_physics)` only when both systems are in `FixedUpdate`.

Do not retune the fixed-step assertion back to `28.125`.

## After that

Still one flat floor, mass 1, and one kinetic friction clamp. The old roadmap's later stages are static versus kinetic friction, then real collision (shapes, normals, more than one surface). Do not start those in the same slice as the schedule move.
