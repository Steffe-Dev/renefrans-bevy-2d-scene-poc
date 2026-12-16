# Map generation: can this WFC port become the README level?

Date: 2026-12-16. Research for a later spec. Collision is out of scope. No generator code was changed. Nothing here was checked by running the game; the layout claims come from the spawn math and the socket rules.

Primary-source record, including the author repo and `rand` 0.8.8: [`procedural-generation-fit.md`](procedural-generation-fit.md). This file is the fit judgment. Where they disagree, the source note wins on library facts and this file wins on what `src/map/rules.rs` builds.

## Verdict

`src/map` cannot satisfy the README by changing the seed mode, the weights, or the wrap flags. It generates a top-down terrain sheet: a solid base tile in every cell, and thin horizontal strips on a second sheet at the same screen positions. The README asks for a side-view course that a seed can replay, with a start, a goal, and room to fall.

`bevy_procedural_tilemaps` 0.5.1 can reproduce a tile grid from an explicit `u64`. That is the seed requirement, and only that requirement. The algorithm decides which tiles may touch. It does not know a jump, a spawn, a goal, or a fall. Putting a side-view tileset into the same solver still leaves playability as a second problem.

The generator that matches this repo is a pure function from one seed to a side-view course. The course is data. Rendering reads it later. Collision reads it later. The current crate stops being the authority for the level.

## What the README requires of generation

From `README.md`. These are the constraints a spec has to meet. Combat, enemies, and score are excluded there, and they stay excluded here.

- One seed produces the level. The same seed and the same build produce the same level. Every random choice comes from that seed. A second source, including one inside a library, breaks a shared link.
- The shared form is a WASM URL query parameter. That parsing is later. The generator itself has to already be a function of an explicit seed, or the URL has nothing honest to store.
- A link is guaranteed for the generator that produced it. Changing the rules may change an old seed. That is accepted. Hiding a rule change inside an unpinned retry loop or an unpinned dependency is not.
- The level is a platformer. The player moves to a target. Reaching it wins. Missing a jump means falling and losing progress. Restarting keeps the seed.
- The level may be larger than the window. The camera follows. The window equalling the map is a current limit.
- Spikes and moving platforms come later, inside the same generator. They are not a second pass with their own randomness.
- The project is learning Bevy and 2D game fundamentals, one tested slice at a time. The physics in `src/physics` stays.

## What chapter 2 actually builds

Source: [Chapter 2, "Let There Be a World"](https://aibodh.com/posts/bevy-rust-game-development-chapter-2/) (fetched 2026-12-16). The crate README says the same library is the engine for that book.

The chapter builds a top-down world of layered sheets: dirt, then grass, water, and props. Its own words: the Z axis is "stacking transparent sheets", and `Direction::ZForward` "makes sense for a 2D top-down view." `with_z_offset_from_y(true)` is Y-sort for that view, explained there with a tree and a rock, not with jump height. The sample grid is `new_cartesian_3d(..., false, false, false)`. The word "platform" does not appear. Terraria is mentioned only as an example of a map that does not wrap.

The chapter states the algorithm's limits directly:

- "No large-scale structure control. WFC focuses on tile compatibility, so it won't automatically create big patterns like one large lake or mountain ranges."
- Complex rules get stuck and restart.
- Larger grids and stricter rules raise failure rate and cost.
- The sample call is `RngMode::RandomSeed`.

The chapter also says `RngMode::RandomSeed` means "same seed = same world every time." The crate source contradicts that sentence. `RandomSeed` draws the seed from `thread_rng` and does not take a caller seed. Reproducibility is `RngMode::Seeded(u64)`. See the library section below. Trust the enum, not that paragraph.

## What this repo generates

The map module is that chapter, with the grass and water sheets replaced by a "platform" sheet. `build_props_layer` is still in `src/map/rules.rs`, commented out, and it still names water sockets that `TerrainSockets` does not have. It is leftover chapter code.

### Axes

`spawn_node` in the crate (`bevy_procedural_tilemaps-0.5.1/src/spawner.rs`) turns a grid index into a world translation:

- world X = `node_size.x` times grid X
- world Y = `node_size.y` times grid Y
- world Z = `node_size.z` times grid Z, plus a Y-sort bias when `z_offset_from_y` is set

`NODE_SIZE` is `(32, 32, 1)`. Two Z layers are one world unit apart. Two Y rows are 32 units apart. Both layers occupy the same screen rectangle. Z is draw order. Screen height is grid Y.

`CartesianGrid::new_cartesian_3d(GRID_X, GRID_Y, GRID_Z, true, false, false)` wraps X and does not wrap Y or Z. The chapter used `false, false, false`. The `true` is a local change. A strip that leaves the right edge continues on the left edge.

`RulesBuilder` is given `Direction::ZForward`, so model rotation spins tiles in the screen plane. That matches the chapter's top-down rotation. It does not turn Z into "up" for jumping. The comments in `build_platform_layer` that call grid Y "up" and "down" are screen directions on that sheet.

### What the sockets force

`GRID_Z` is 2. There is one base model. Its X and Y sockets are `base.material`, connected only to itself. Its `layer_up` is connected, through `add_rotated_connection`, to the platform sheet's `layer_down`.

The platform sheet has three models:

- Air, weight `1.0` (`DEFAULT_MODEL_WEIGHT`). No sprite. X and Y sockets are `void`.
- Strip middle, weight `0.2`. Sprite `"platform"`. Continues through X (`material` to `material`). Y sockets are `platform_and_void`, which connects only to `void`.
- Strip end, weight `0.02`, plus a 180° copy for the other end. The outer X socket connects only to `void`.

So a platform cell's neighbours above and below on the sheet must be air, and the strip runs along X. "One tile tall" is one row of the top-down sheet, not a side-view floor with air underneath.

Air's `layer_down` is not connected to air's `layer_up`. The base sheet is the only model that can sit under the platform sheet. Every column is base at Z = 0 and either air or a strip tile at Z = 1. The 25 by 18 window is a solid carpet of `"base"` sprites. Strip sprites are decals on that carpet. There is no cell that is empty in the side-view sense, because the base tile occupies every `(x, y)`.

Weights only change how often a strip appears. They cannot open a hole in the base carpet. The base model has no alternative.

### What the rest of the game can see

`ProcGenSimplePlugin` runs in `Update`. On success it spawns child sprites and leaves the `Generator` on the entity, so `to_grid_data()` is `Some` once the status is `Done`. Nothing in this repo reads it. `ModelsAssets` only contains a model index that had at least one asset (`bevy_procedural_tilemaps-0.5.1/src/assets.rs`). The air model is an empty asset list, so `spawn_node` skips it. The sprites are not a copy of the grid. `SpawnableAsset.components_spawner` is always a no-op, so a spawned tile has no solidity component.

`MapPlugin` inserts `Ground::new(PLAYER_BOTTOM)`. `PLAYER_BOTTOM` is the bottom of the rectangle `TILE_SIZE * GRID_Y`, plus half the player height. It does not read a generated cell. `main.rs` sizes the window to that same rectangle. The player spawns at startup at `x = 100` and that Y, while the plugin may still be collapsing the grid.

There is no map test. `docs/handoffs/16-12-26-headless-test-pyramid.md` records that integration tests insert their own `Ground` and do not add `MapPlugin`.

The output of generation is sprites plus a single ground line derived from the grid size.

## What the library actually guarantees

Crate `bevy_procedural_tilemaps` 0.5.1, crates.io, repository `jamesfebin/bevy_procedural_tilemaps`. It is a Bevy 0.20 wrapper. The solver is `procedural_tilemaps_core` 0.5.0, described in its README as a trimmed fork of Gilles Henaux's `ghx_proc_gen` for "lightweight 2D tilemap generation with Wave Function Collapse / Model Synthesis." License MIT OR Apache-2.0. `Cargo.toml` in the crate requires Rust 1.97.1. The repo already uses nightly, so the toolchain is not the blocker.

`procedural_tilemaps_core` 0.5.0, read from the local cargo registry:

- `RngMode::Seeded(u64)` copies that seed into `StdRng::seed_from_u64`.
- `RngMode::RandomSeed` does `rand::thread_rng().gen::<u64>()` once, in `InternalGenerator::new`. `rand` 0.8.8 documents `thread_rng` as seeded from `OsRng`. `Generator::seed()` can report the draw afterwards. Nothing in this repo reads `seed()`. `getrandom` 0.2.17, which backs `OsRng`, does not support `wasm32-unknown-unknown` unless the `js` feature is on. The `Seeded` path does not call `thread_rng`.
- On a contradiction, `reinitialize` draws the next `u64` from the current `StdRng` and reseeds with it. The docs on `RngMode` say a later success is a deterministic function of the starting seed: starting from an intermediate seed skips the failed attempts and lands on the same success.
- `generate` tries `0..=max_retry_count`. The builder default is `DEFAULT_RETRY_COUNT` (50), so 51 attempts. This repo never calls `with_max_retry_count`, so 50 is part of the current behaviour.
- If those attempts fail, `generate_grid` returns `Err` and leaves the generator failed. The next `generate_grid` reseeds and continues. `ProcGenSimplePlugin::generate_and_spawn` keeps the entity pending and calls `generate_grid` again next frame. The retry chain does not stop at 50. It is still a function of the starting seed, and it is also unbounded in frames.
- After a success, `Generator::seed()` is the successful attempt's seed, which can differ from the seed passed to `RngMode::Seeded`.
- Neighbour lists are built with a `BTreeSet` because, in the crate's words, "HashSet order is not deterministic." Model choice is `rand` 0.8 `WeightedIndex` over `f32` weights. Minimum-remaining-value breaks ties with `f32` noise from the same `StdRng`, at most `1e-2`.
- `CartesianGrid::new_cartesian_2d` exists. A side-view grid is expressible. The plugin can spawn it. That does not add a notion of reachability.
- `Generator::generate_grid` returns `GridData` of `ModelInstance`. After success the plugin leaves that state on the `Generator` component. `to_grid_data()` is `None` while status is `Ongoing` or `Failed`. A second `generate_grid` after `Done` advances the retry chain and builds a different grid. This repo never reads the component.
- Observers use `crossbeam_channel`. This repo registers none. Generation in the simple plugin is single-threaded on `Update`. No second entropy source showed up in that path after the initial `thread_rng` draw.

`rand` 0.8.8 documents `StdRng` as ChaCha12 in this lockfile (`rand_chacha` 0.3.1) and tells the reader not to treat it as reproducible: the algorithm "may change in any release" and a reproducible generator should use `rand_chacha` directly. Same seed plus this lockfile is the case the current source supports. Same seed plus a later `rand` is a case those docs exclude. A two-process comparison was not run. A spec that kept this crate would pin `rand_chacha` on purpose, and would still golden-test the grid, because the tie-break and the weighted draw are `f32` operations.

The solver's vocabulary is sockets and weights. `ModelSelectionHeuristic` has one variant, `WeightedProbability`. There is no constraint for "a body under gravity can move from cell A to cell B", and no result type for spawn or goal.

## README requirements against this implementation

| Requirement | What the code does |
| --- | --- |
| Same seed, same build, same level | `RngMode::RandomSeed` draws from `thread_rng` at generator construction. Two launches do not share a seed. |
| All randomness from the seed that will be shared | The draw happens inside `InternalGenerator::new`. The successful seed is not stored. Failed attempts then walk a chain of derived seeds. |
| A course from a start to a goal | No spawn cell and no goal cell. The player position is a constant in `src/characters/spawn.rs`. |
| Missing a jump falls | Every `(x, y)` has a base tile. `Ground` is one horizontal line at the bottom of the rectangle. |
| Level larger than the window | `GRID_X` and `GRID_Y` are both the map and, in `main.rs`, the window. The chapter warns that larger grids make this solver fail more often. |
| Restart keeps the seed | There is no seed to keep. A new `Generator` with `RandomSeed` draws again. |
| Later spikes and moving platforms from the same seed | A spike painted by another socket pass would be local decoration on the sheet. It would not sit on a route, and a second collapse would be a second random procedure unless it consumed the same stream in a fixed order. The plugin does not expose that stream. |
| Testable one slice at a time | The map runs only as a Bevy plugin that needs the asset server and spawns sprites. The physics tests already avoid `MapPlugin`. |

Changing `RandomSeed` to `Seeded` would make the sheet reproducible. The sheet would still be the wrong level. That change is worth understanding and not worth building on.

## Why a new ruleset in this library still fails the README

`new_cartesian_2d` could place solid, air, and platform tiles in the screen plane. Local sockets can force edges to look tidy. They can force a strip to be one tile thick. The chapter's own limit still applies: the solver does not aim at a large-scale pattern. "There is a path from the left landing to the right landing under this jump" is a large-scale pattern. It depends on gravity (`-500`), the jump impulse (`600`), and horizontal force (`1500` on the ground, `900` in the air) in `src/physics/physics.rs` and `src/characters/movement.rs`, integrated by `step_body`.

A practical attempt inside the library is: collapse a side-view grid, then reject results that are not traversable, and let the built-in reseed run. The reachable check is then the real generator. The solver is an unpinned proposal distribution. Its failure rate climbs with the grid, which is the opposite of "the level may be larger than the window." The shared seed would mean "start here and accept the first retry that passes the check," so the link's meaning includes the retry budget, the heuristic, the weights, and `rand` 0.8. The README allows a generator to change. It does not need that much hidden machinery to place a few floors.

Pinned starts through `with_initial_nodes` can force two cells. They cannot force the jump between them. Filling the rest with WFC can wall the path off.

Keeping the crate as decoration on top of a real course is a second generator. The README forbids a second random source. A decorative pass that shares the stream can still contradict the course.

The learning cost matches the mismatch. The book uses the library so the reader can skip the collapse implementation and design tiles. This repo's next lesson is a seeded course and a jump, in slices, with tests. Socket algebra on a top-down sheet does not become that lesson by adding models.

## The alternative the spec should target

A pure function, owned by this crate, with one `rand_chacha::ChaCha12Rng` (or `ChaCha8Rng`) seeded from the caller's `u64`. `rand` 0.8.8's own `StdRng` docs say to use that crate when the sequence has to survive a dependency bump. No `thread_rng`. No `OsRng`. No Bevy schedule inside the function. No asset load. The tests call it directly.

The value it returns is a course, not a sprite list:

- Tile coordinates, X to the right, Y up.
- A sequence of landings. Each landing is a horizontal solid span: inclusive tile X range, and one tile Y.
- Spawn on the first landing. Goal on the last landing.
- Every other cell in the used rectangle is empty, including the cells under a gap, so a missed jump has somewhere to fall.
- The window size is not an input. The camera is a later reader of this data.

The single random stream is consumed in a fixed order that the spec writes down:

1. For each step after the first landing, one horizontal gap and one vertical step, both inside a jump budget passed into the function.
2. The goal is the last landing, not an extra random draw.
3. Later, spikes and moving platforms draw from this same stream after the route exists. Inserting a draw earlier changes old seeds. That is a rule change, and the README already allows it, as long as it is visible.

Every seed includes at least one gap whose width is in `1..=max_gap`, with empty cells beneath it. Otherwise a shared link can be a flat floor, and "missing a jump means falling" is not a property of the level.

The jump budget is an argument, not a constant buried in the generator. It has to be derived from `step_body`, gravity, the jump impulse, and the horizontal forces, in its own slice, before landings are placed. The continuous approximation `v² / (2g)` is not the authority; the discrete stepper is. Friction is still unfinished (`docs/handoffs/16-12-26-headless-test-pyramid.md`), so the first budget should be an explicit conservative input and part of the generator's recorded rules. When the integrator changes, the budget changes, and old seeds may change. That is the README's rule-change rule, applied honestly.

X does not wrap. The last landing is an end.

`bevy_procedural_tilemaps` leaves the dependency list when the map module no longer calls it. The socket, model, and spawner code leaves with it. The atlas sprites `"base"` and `"platform"` can be reused by a later render slice. They are not the level.

Until the collision slice, `Ground` can remain a single Y so the current physics tests and the current movement keep working. The generated course will not match that line. The spec should say so, and should not smuggle a tile solver into the generator slice. The course is the data the collision slice will read.

Smith, Whitehead, Mateas, Treanor, March, and Cha, "Launchpad" (*IEEE TCIAIG*, 2011, https://users.soe.ucsc.edu/~ejw/papers/Smith-Launchpad-TCIAIG-2011.pdf) is the primary source for a platformer generator whose playability comes from a jump model: avatar size, maximum speed, initial jump velocity, and jump height. The landing course above is that guarantee in a smaller form. It is not Launchpad's rhythm grammar. Adopt the grammar when a span course is too dull to play, which is the same moment a chunk grammar becomes worth it.

A chunk grammar (authored rooms joined by a seeded choice of doorway) is that later step. It is a worse first slice: there is no room set yet, and the tests would be about content ids rather than about the jump.

## Facts a spec has to freeze

1. The public result is a `Level` value the tests can build by hand and the generator can return. Spawn, goal, and solid spans are fields. Sprites are not.
2. `generate(seed, budget, length) -> Level` is the only random consumer. The RNG type is `rand_chacha`'s ChaCha12 or ChaCha8, named in the code, not `StdRng`. The order of draws is part of the rules.
3. A golden test: one seed, two calls, equal levels. A second test: a known seed equals a fixture written out in the test. That fixture is the future URL's meaning.
4. For every pair of consecutive landings, the gap and the step are inside the budget. At least one gap is non-zero. The cells under that gap are empty.
5. Spawn lies on the first span. The goal lies on the last span.
6. `length` can exceed the window. `main.rs` stops using the map size as the window in a later slice, not inside the generator.
7. The budget's units are tiles, and the conversion from `step_body` is a separate tested function. The generator does not call `step_body` and does not read `MovementTuning` from the ECS.
8. Retry does not exist. A seed that draws a value outside the budget is clamped into range, or the draw is already in range. There is no "try another seed and keep the first one in the URL."
9. The current `PLAYER_BOTTOM` ground line remains until collision, and it is not a stand-in for the course.
10. Spikes and moving platforms are absent from the first generator slices. The draw order above reserves their place after the route.

## Slice order the spec can follow

This is the sequence. It is not the spec, and it is not an implementation.

1. `Level`, with hand-built values and tests that read spawn, goal, and a span. No randomness.
2. The seeded stream, tested by two equal calls and one fixture. No tiles yet.
3. The jump budget function, tested from the stepper's arithmetic. No tiles yet.
4. `generate`, with the invariants in "Facts" 4 and 5. Each invariant is a test that fails while the body is missing.
5. A render slice that stamps the existing atlas onto the spans. The window and the camera stay as they are until their own slice.
6. An explicit default seed for `cargo run`, passed into `generate`. URL parsing and WASM after that.
7. Collision reads `Level`. Only then does `Ground`'s single Y retire.
8. Spikes, then moving platforms, each consuming the stream after the route.

## Sources read

- `README.md`, `AGENTS.md`
- `src/map/generate.rs`, `rules.rs`, `sockets.rs`, `models.rs`, `assets.rs`, `tilemap.rs`, `mod.rs`
- `src/main.rs`, `src/characters/spawn.rs`, `src/characters/movement.rs`, `src/physics/physics.rs`, `src/physics/utility/body_step.rs`
- `docs/handoffs/16-12-26-headless-test-pyramid.md`
- `Cargo.toml`, `Cargo.lock` entries for `bevy_procedural_tilemaps` 0.5.1 and `procedural_tilemaps_core` 0.5.0
- Cargo registry sources: `bevy_procedural_tilemaps-0.5.1` (`lib.rs`, `simple_plugin.rs`, `spawner.rs`, `Cargo.toml`, `README.md`) and `procedural_tilemaps_core-0.5.0` (`generator.rs` `RngMode`, `generator/builder.rs`, `generator/internal_generator.rs`, `generator/rules.rs`, `generator/socket.rs`, `generator/node_heuristic.rs`, `generator/model.rs`, `grid/cartesian/grid.rs`)
- Chapter 2, fetched 2026-12-16: https://aibodh.com/posts/bevy-rust-game-development-chapter-2/
- Author repo `chapter2/src/map/generate.rs` and `chapter1/src/player.rs`, cited from [`procedural-generation-fit.md`](procedural-generation-fit.md): finished grid is `GRID_Z = 5`, wrapping `false, false, false`, and the chapter 1 player walks on four arrows at 140 px/s with no jump
- `rand` 0.8.8 `src/rngs/std.rs` and `src/rngs/thread.rs`, and `getrandom` 0.2.17's `wasm32-unknown-unknown` note, via the same source note
- Launchpad PDF, as cited in that note

## Not established

- No play session, so the on-screen overlap of the two sheets was not photographed. It follows from `spawn_node` and the sockets.
- No two-process run of `RngMode::Seeded`, so cross-process `f32` stability was not measured.
- The chapter's later promised fix for "no large-scale structure" was not published in the page that was fetched. It would not remove the jump-budget requirement if it is more WFC.
- Jump height in tiles was not computed. The stepper is discrete, friction is unfinished, and a number here would become a false constant in the spec.
