# Map generator MVP

Written 2026-12-16. This file is the curriculum and the spec. The research notes under `docs/research/` explain why the wave-function-collapse map cannot become the README level. Where those notes and this file disagree, this file wins.

Static friction and the hand-built `Level` are accepted. Every later TODO is `pending`. The map still collapses a top-down sheet through `bevy_procedural_tilemaps`. The static limit is `1000`, in `step_body`. A resting grounded body at or below that limit stays put, and every other grounded horizontal step still uses the kinetic clamp.

## How an agent uses this file

Read `AGENTS.md` before anything else. The developer writes every test and every body. Bevy in this repo is 0.20.1.

Find the first TODO whose status is not `accepted`. Teach its concept, point at the rules in this file, and name the observable result. Then stop. Leave the signature, the tests, and the body to the developer.

Split that teaching into two labeled parts. **Context** holds the concept, the rules, and the arithmetic. **Task** holds only what the developer writes or checks, where it goes, and the result that ends the slice. The task does not restate the context.

A compiling test can still be the wrong test. Check the developer's expectations against the rules. When one disagrees, show the arithmetic for that disagreement only, and leave the correction to the developer. Marking a TODO accepted comes with no preview of the next solution.

When the developer shows code, review it for idiomatic Rust in the same turn. Look at ownership and borrowing, names, the standard library, and the patterns of the surrounding file. State the findings. Cite the line for each one. A review with no findings says so. Leave the edit to the developer.

When the work satisfies the TODO, edit this file in the same turn:

- Set the status to `tests accepted` or `accepted`.
- Add the date and a short note of what was verified.
- Rewrite a later TODO only when the accepted work contradicts it, and say what changed in the note.

Status is one of `pending`, `tests accepted`, `accepted`. A function with behavior has two TODOs: the tests, then the body. The body TODO stays `pending` until the tests are `accepted`.

Physics does not import the map module. Tests live in the library, next to the code they watch. Integration tests keep building their own `Ground` and do not add `MapPlugin`.

## Rules

### Friction warm-up

Today's kinetic clamp lives in `step_body`. After horizontal speed gains `net_force.x * dt`, a body that was grounded at the start of the step loses up to `friction * dt` of horizontal speed, and a remainder smaller than that is set to zero. The magnitude passed in today is `750`, from `1.5` times the gravity magnitude `500`. A resting body with a horizontal force at or below `750` already stays still for one step. A new test of that case would pass on the current solver.

The warm-up adds a static limit, a named constant in `step_body`. The developer chose `1000`. It is strictly above `750` and strictly below `ground_force` (`1500`). The kinetic magnitude stays the `friction` argument, computed in `apply_physics` from `FRICTION_COEFFICIENT`.

- A resting grounded body, given a horizontal force above `750` and at or below the static limit, keeps its velocity and its position. This fails on today's solver.
- The same force, when the horizontal speed at the start of the step is already non-zero, still takes the kinetic clamp.
- A resting grounded body, given a force above the static limit, starts moving. Holding right applies `1500`, which stays above the limit, so walking still starts.
- Airborne steps and the vertical jump path stay as they are.
- One flat floor, mass 1.

Accepted 2026-12-18. The "After that" section of `docs/handoffs/16-12-26-physics-solver-and-fixed-step.md` points here. The limit lives in the stepper rather than beside `FRICTION_COEFFICIENT`, because the regime needs the incoming horizontal speed.

### Geometry

One module under `src/map` holds the sizes the rest of this plan shares.

- Tile edge is `32`.
- Body edge is a second name defined as the tile edge. A later change to the body is that one line. Halves are computed from the edge.
- The window grid is `25` by `18` tiles.
- The landing-width cap is `12`, the greatest integer strictly below half of `25`.

The bump check and the jump probe receive these sizes as arguments. Gravity (`-500`), the jump impulse (`600`), `ground_force` (`1500`), `air_force` (`900`), the friction magnitude, the ground tolerance, and the fixed timestep (`1/64` second) stay the names the stepper and `MovementTuning` already use. The probe reads those names.

### Level

A `Level` stores horizontal spans, a spawn cell, and a goal cell. Coordinates are `i32` tile coordinates, X to the right and Y up. A span is an inclusive X range at one Y. Every cell that is not in a span is empty.

`length` is the number of landings and is at least 2. Lengths below 2 are outside this plan. The first landing starts at tile `(0, 0)`. Spawn is `(0, 0)`, the left cell of that landing. The goal is the rightmost cell of the last span.

A gap is the count of empty columns between two spans. The next span starts at `previous_end_x + gap + 1`. Its Y is `previous_y + step`.

### Body box and the bump check

`step_body`'s position is the feet and the horizontal center. The body box stands on the feet: vertically `[y, y + body_edge)`, horizontally `[x - body_edge / 2, x + body_edge / 2)`. A landing's solid is the one tile under its surface. The surface of tile row `r` is `r * tile_edge`. The solid occupies `[surface - body_edge, surface)` in Y and the column's half-open X range `[i * tile_edge, (i + 1) * tile_edge)`. Standing on the surface, the box and the solid meet at the surface and do not overlap.

The start pose is the center of column `0`, standing on surface `0`.

The bump check is a pure function beside `step_body`. Its only caller in this plan is the jump probe. Tests hand it positions. It takes the feet, the destination column, the destination row, and the two edges. A body-box function and a column-solid function, beside the check, turn those arguments into the two half-open rectangles. The check asks those functions. The probe passes the pose from `step_body` and the candidate column. It does not build the rectangles. Collision later absorbs the check and the column solid. The body box remains. A trace bumps a destination when the box intersects that column's solid while the feet are still below the surface. The check carries a comment that it is provisional and should be consolidated with the collision engine when that engine exists.

The destination under test is that single column. Extra tiles of a wider landing are the same surface, and this pass does not re-test them. A shoulder clipping the next tile of a wide platform is a known hole, recorded again in Later.

### Jump probe

The probe is a pure function beside the stepper. It does not read the ECS, it does not draw random numbers, and it does not start Bevy. Each pass does one fixed step the way the game already does: choose the horizontal force from the grounded flag (`ground_force` on the ground, `air_force` in the air), add gravity, add the jump impulse while grounded, and call `step_body` with `dt = 1/64`. The ground line stays at the start surface for the whole jump. The trace ends when the body is grounded on that surface again.

One jump, from rest, on the first step. The takeoff hold is left, right, or neither. One later step may switch the hold to left, right, or neither. A second reversal, a run-up before the jump, and a second jump are outside this family.

A pad is legal when one of those traces crosses its surface on the way down and that same trace does not bump that pad. Crossing means the previous feet were above the surface and the new feet are on or below it, the vertical velocity is downward, and the horizontal center lies in the destination column. One step may cross several tile surfaces. A pad that only lies between the furthest traces stays off the list. A bump against one pad removes that pad for that trace. Another pad the same trace reaches cleanly can still be legal.

The source landing is column `0` and one tile wide. Destination column `D` has gap `D - 1`. The step is the destination surface divided by the tile edge. The probe keeps pairs with `gap >= 0` and `step >= 0`, once each, sorted by gap, then by step.

The function returns that list, or an error a test can assert when no pair has a gap of at least 1. Startup treats that error as fatal. It does not substitute a flat floor.

The probe runs after the friction warm-up, so the takeoff it sees is the one the warm-up left in `step_body`. Map startup extracts the tuning numbers and passes them in.

### Generate

`generate` takes the caller's `u64`, the legal list, and `length`. It does not call the stepper or the bump check. Its tests pass a hand-built list. The list is the caller's duty: it contains at least one pair whose gap is at least 1.

The stream is `rand_chacha::ChaCha12Rng`, seeded from that `u64`. `rand_chacha` becomes a direct dependency on the generate slice. The lockfile already resolves `0.3.1`.

Draws, and nothing else, in this order:

1. Width of the first landing, a uniform integer in `1..=12`.
2. For each later landing, one uniform index into a list, then one width in `1..=12`.

The first of those later landings indexes the pairs whose gap is at least 1, in their existing sorted order. Each landing after that indexes the whole list. Every seed therefore has at least one empty column. Courses rise or stay level because the list has no negative step. X does not wrap.

### Placements and spawn

A pure function turns a `Level` into placements: a sprite name and a tile coordinate for each solid cell. Tests call it and do not open a window.

| Role | Sprite | Pixel origin on the sheet |
| --- | --- | --- |
| Left cell of a landing at least two tiles wide | `green_grass_side_l` | `(64, 96)` |
| Right cell of a landing at least two tiles wide | `green_grass_side_r` | `(96, 64)` |
| Middle cell, and a landing one tile wide | `green_grass` | `(160, 0)` |
| Spawn cell | `tree_stump_1` | `(192, 128)` |
| Goal cell | `yellow_grass` | `(0, 256)` |

Spawn and goal win when they sit on an end. Empty cells produce no placement. The sheet is `256` by `320`. The render slice registers these five names in `TILEMAP`. The catalog today only names `platform` (the chapter sheet's water cell at `(32, 192)`) and `base` (at `(32, 224)`, a cell the chapter catalog leaves unnamed).

The spawn slice runs seed `1` through the probe and `generate`, draws the placements, and centers the bounding box of the solid tiles on the world origin. The on-screen character stays the current 64 by 64 sprite, at the current spawn point. `Ground` stays the single line at `PLAYER_BOTTOM`. The course for seed `1` fits in the `25` by `18` window. The developer chooses `length` so that this is true. Until this slice, `cargo run` still shows the current carpet.

Removing `bevy_procedural_tilemaps` is the following slice. The atlas image, `tilemap.rs`, and the loader that does not depend on that crate stay.

### Known limits

These are accepted holes, not forgotten work.

- The probe certifies one jump from rest with one change of direction. It does not carry landing speed into the next jump.
- A bump throws out that trace for that pad. The probe does not bounce the body and continue.
- The only solid in the probe is the destination column. Wide-platform shoulder clips wait for collision.
- The visible sprite is still 64 by 64, so it can extend outside the one-tile box.
- The drawn course and the body the player walks with disagree until collision. The player stands on `Ground`, not on the first landing.
- Samples are once per fixed step.

## TODOs

### 1. Static friction tests

- Status: `tests accepted`
- Note: 2026-12-17. The limit in the step tests is `1000`. Rest at that force expects the origin and fails on the kinetic clamp with velocity `250` and position `250`. The same force from speed `40`, and rest at `1001`, expect the kinetic clamp.
- Concept: static friction is a higher threshold that keeps a resting body still. The kinetic clamp already does that job for forces at or below `750`, so the new result has to sit above that magnitude.
- Responsibility: tests that watch `step_body` for the three friction results in the rules.
- Observable result: a force inside the open band fails on the current solver, and the two neighboring results are stated too. The body is still the kinetic clamp.

### 2. Static friction body

- Status: `accepted`
- Note: 2026-12-18. `STATIC_FRICTION` is `1000` in `step_body`. Rest at that force stays at the origin. The same force from speed `40`, and rest at `1001`, take the kinetic clamp. Airborne motion, the jump, and `friction_can_stop_horizontal_velocity` stayed green.
- Concept: the regime is chosen from the horizontal speed at the start of the step. Below the static limit, a resting body never leaves rest. Above it, the existing kinetic clamp is the sliding behavior.
- Responsibility: the static limit in `step_body`, and the branch that reads the incoming horizontal speed. The kinetic magnitude stays the `friction` argument.
- Observable result: the tests from TODO 1 pass. Airborne motion and the jump path are unchanged. The "After that" section of `docs/handoffs/16-12-26-physics-solver-and-fixed-step.md` points at this plan.

### 3. Level

- Status: `accepted`
- Note: 2026-12-18. Spans `0..=2` at y `0` and `5..=6` at y `1` report spawn `(0, 0)`, goal `(6, 1)`, and those spans. The body edge is the tile edge `32`. The landing cap is `12`.
- Concept: the level is data. Spans, spawn, and goal are the whole course. Sprites, the stepper, and random numbers come later.
- Responsibility: the geometry constants and a `Level` a test can build by hand.
- Observable result: a hand-built course reports its spawn, its goal, and its spans under the coordinate rules above.

### 4. Bump-check tests

- Status: `tests accepted`
- Note: 2026-12-18. Feet are `Vec2` and the edges are `f32`. Against column `0`, row `0`: `(16, 0)` standing, `(48, -16)` column edge, and `(16, -64)` below the solid expect no bump. `(16, -16)` expects a bump and fails while `check_for_bump` returns `false`.
- Concept: `step_body` has one ground line and will never report a tile hit. Overlap is a separate geometric question about the box standing on the feet.
- Responsibility: tests that hand positions to the bump check, including a clean crossing and an overlap while the feet are still below the surface.
- Observable result: the tests encode the box rules and fail while the function is a stub.

### 5. Bump-check body

- Status: `pending`
- Concept: half-open ranges let the standing box meet the solid at the surface without overlapping it.
- Responsibility: the pure function beside `step_body`, taking its sizes as arguments.
- Observable result: the tests from TODO 4 pass. The function's comment says the check is provisional and should be consolidated with the collision engine when that engine exists.

### 6. Jump-probe tests

- Status: `pending`
- Concept: vertical motion for one jump is fixed by the impulse and gravity. Horizontal holds change where the body is when the feet come back through a surface. Playable here means one traced policy lands cleanly, not that the Bevy app was played.
- Responsibility: tests that call the probe with the real tuning numbers and the sizes, and tests that assert the error when every reached pad has gap `0`.
- Observable result: the expected list is the one the rules describe (unique, non-negative, sorted, bump-filtered). The tests fail while the probe is a stub.

### 7. Jump-probe body

- Status: `pending`
- Concept: a small family of traces is enough for one reversal in the air. The legal list is those landings, not the rectangle that contains them.
- Responsibility: the loop around `step_body`, the bump check on each destination, and the sorted list or the error.
- Observable result: the tests from TODO 6 pass. The probe draws no random numbers and reads no ECS resources.

### 8. Generate tests

- Status: `pending`
- Concept: once the legal jumps exist, a seed only picks among them. The same seed and the same list produce the same course, and the draw order is part of the course.
- Responsibility: tests that pass a hand-built list and a seed, covering two equal calls, the first gap being at least 1, later gaps being allowed to be 0, widths inside `1..=12`, and spawn and goal on the end cells.
- Observable result: the tests state those results from the draw rules and fail while `generate` is a stub.

### 9. Generate body

- Status: `pending`
- Concept: one `ChaCha12Rng` stream, consumed in the order the rules list. A draw that is already inside its range needs no retry and no clamp.
- Responsibility: `generate`, plus `rand_chacha` as a direct dependency.
- Observable result: the tests from TODO 8 pass. No other random draws exist.

### 10. Placement tests

- Status: `pending`
- Concept: a sprite is a picture of a cell's job. The sheet was drawn for a top-down map. Using its grass edges and two markers is a placeholder, and it is still a pure function of the `Level`.
- Responsibility: tests that build a `Level` by hand and read the placements, including a one-tile landing, a wider landing, and spawn and goal sitting on ends.
- Observable result: the names match the role table. Empty cells are absent. The tests do not open a window, and they fail while the function is a stub.

### 11. Placement body

- Status: `pending`
- Concept: walk the spans, name each cell from its job, and let spawn and goal replace the edge sprite.
- Responsibility: the pure placement function.
- Observable result: the tests from TODO 10 pass.

### 12. Spawn the course

- Status: `pending`
- Concept: startup is the first caller that threads the pieces. The probe decides which jumps exist. The seed only picks. The window still shows the whole default course, so the eye can check the picture before a follow camera exists.
- Responsibility: seed `1`, a `length` whose course fits the `25` by `18` window, the probe, `generate`, the placements, and sprites centered on the origin. Register the five atlas names. Stop spawning the wave-function-collapse generator.
- Observable result: `cargo run` shows that course. The player and `Ground` are unchanged. A probe error stops startup.

### 13. Remove the wave-function-collapse crate

- Status: `pending`
- Concept: the crate was the level's authority. The level is now the `Level` value. Leaving the crate in the graph keeps a second generator available.
- Responsibility: drop `bevy_procedural_tilemaps` and the modules that only served it. Keep the atlas image, `tilemap.rs`, and the loader the spawn slice uses.
- Observable result: the game builds, `cargo run` still shows the seed-`1` course, and the dependency list has no `bevy_procedural_tilemaps`.

## Later

An agent does not start these from this plan. They stay here so they are not lost.

1. A camera that follows the player.
2. A window smaller than the level.
3. The seed from the URL, on the WASM build.
4. Reaching the goal.
5. Collision that reads `Level`, retires the single `Ground` line, and absorbs the provisional bump check.
6. Spikes, drawing from the same stream after the route exists.
7. Moving platforms, drawing after spikes.

Inserting a new draw ahead of the width and index draws changes what old seeds build. That is a visible rule change, and it belongs in the plan that adds it.
