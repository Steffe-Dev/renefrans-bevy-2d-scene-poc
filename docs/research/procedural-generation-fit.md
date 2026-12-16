# Procedural-generation fit: `bevy_procedural_tilemaps` 0.5.1 and the chapter 2 generator

Date: 2026-12-16

## Question

The repo is a Bevy 0.20 learning project for a small 2D platformer. Map generation uses `bevy_procedural_tilemaps` 0.5.1, following the generator in [The Impatient Programmer's Guide to Bevy and Rust, Chapter 2](https://aibodh.com/posts/bevy-rust-game-development-chapter-2/). Can that library, and that tutorial's generator model, satisfy the README's procedural-generation goals?

Collision is out of scope. This note records primary sources. It is not a spec and it does not propose code.

The fit judgment, including what `src/map/rules.rs` actually builds, is [`map-generation-evaluation.md`](map-generation-evaluation.md). Library facts in that file were corrected against this note.

The README goals that bound the question, quoted from `README.md`:

> Every level is generated from a seed. The same seed and the same build must produce the same level. All randomness in generation has to come from that seed. A shared link cannot replay a map if some other random source can change it.

> The level may be larger than the window, and the camera follows the player. The window matching the whole map is a current limit, not the target.

> Reaching the goal wins. Missing a jump simply means falling and losing progress, hitting a hazard respawns the player. Restarting keeps the same seed.

> Spikes and moving platforms are in scope later. Combat, enemies, and score are not. Do not add them, and do not design level rules around them.

> The intended release is a WASM build on the web. The seed is a query parameter, so copying the URL shares the level.

> A link is guaranteed only for the generator that produced it. Changing generation rules can change what an old seed builds. Do not add a second, hidden source of randomness.

`README.md` also says the file "is direction, not a setup guide" and "If it disagrees with the code, the code wins." Its description of the current map ("a solid base layer, and one-tile-tall platform strips") is quoted only as the README's claim. This note does not re-derive `src/map/rules.rs`.

## Sources read

| Source | What it is |
| --- | --- |
| `README.md`, `AGENTS.md` | Project direction and the teaching agreement. |
| `Cargo.toml`, `Cargo.lock` | Resolved crate versions and checksums. |
| `src/map/generate.rs`, `src/map/mod.rs` | Names of the library APIs this repo calls. Socket rules were not re-derived. |
| https://aibodh.com/posts/bevy-rust-game-development-chapter-2/ | Chapter 2, "Let There Be a World" (page dated 11 Oct 2025 in the fetch). HTML was also fetched to recover links the markdown conversion dropped. |
| https://github.com/jamesfebin/ImpatientProgrammerBevyRust | Author repo linked from that page. Read: repo README (via search snippet of the README), `chapter2/src/map/generate.rs`, `chapter1/src/main.rs`, `chapter1/src/player.rs`, on `main`. |
| Registry copy of `bevy_procedural_tilemaps` 0.5.1 | `C:\Users\fstef\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\bevy_procedural_tilemaps-0.5.1`. Cargo.lock checksum `499545c1d0adeb166d75ba4d4f384b55158def592045118c1c01921977af0fc0` matches the crates.io 0.5.1 checksum. |
| Registry copy of `procedural_tilemaps_core` 0.5.0 | Same registry index. This is the crate that implements generation. The integration crate re-exports it as `proc_gen`. |
| https://crates.io/api/v1/crates/bevy_procedural_tilemaps and `/0.5.1` | Published repository, license, Bevy-facing description. |
| https://github.com/jamesfebin/bevy_procedural_tilemaps | Repository named by the published `Cargo.toml`. README matches the README shipped in 0.5.1. |
| https://raw.githubusercontent.com/Henauxg/ghx_proc_gen/main/README.md | Upstream the fork credits. The GitHub HTML view of this repo returned no README body; the raw file did. |
| Registry `rand` 0.8.8, `rand_core` 0.6.4, `getrandom` 0.2.17 | RNG construction behind the generator. Cargo.lock pins `rand_chacha` 0.3.1 for `rand` 0.8.8. |
| https://raw.githubusercontent.com/mxgmn/WaveFunctionCollapse/master/README.md | Maxim Gumin's definition of Wave Function Collapse. Read because the upstream README cites it. The published 0.5.0/0.5.1 sources do not name Gumin. |
| Smith, Whitehead, Mateas, Treanor, March, and Cha, "Launchpad: A Rhythm-Based Level Generator for 2-D Platformers," *IEEE TCIAIG*, vol. 3, no. 1, March 2011. PDF: https://users.soe.ucsc.edu/~ejw/papers/Smith-Launchpad-TCIAIG-2011.pdf | Primary source for one platformer generator that reasons about jumps. DOI `10.1109/TCIAIG.2010.2095855`. |

`bevy_procedural_tilemaps` 0.5.1 depends on `procedural_tilemaps_core` 0.5.0 with feature `bevy` (`bevy_procedural_tilemaps-0.5.1/Cargo.toml`). Generation behavior below is from the core crate unless the Bevy plugin is named.

## Findings

### 1. Identity, Bevy version, license

The published crate is not `gschup/bevy_procedural_tilemaps`. `Cargo.toml` in 0.5.1 sets `repository = "https://github.com/jamesfebin/bevy_procedural_tilemaps"`. crates.io 0.5.1 repeats that repository, license `MIT OR Apache-2.0`, `rust_version` `1.97.1`, and the description "Lightweight 2D tilemap generation with Wave Function Collapse / Model Synthesis for Bevy". The README says it is "a streamlined fork of Gilles Henaux's `ghx_proc_gen`" and "powers the procedural-generation chapters" of the AIBodh book.

Bevy compatibility, from that README:

> | `bevy_procedural_tilemaps` | Bevy | `procedural_tilemaps_core` |
> | 0.5.x | 0.20 | 0.5.x |

The integration crate depends on `bevy` version `"0.20"` and enables `bevy_asset`, `bevy_render`, `bevy_camera`, `bevy_sprite`, `bevy_sprite_render`, `bevy_image`, `bevy_window`, and `multi_threaded`. This repo's `Cargo.toml` depends on `bevy` `0.20.1` and `bevy_procedural_tilemaps` `0.5.1`. The lockfile resolves those together. This note did not recompile them.

The core crate's `bevy` feature is optional. Its README says default features do not depend on Bevy, and "For generation without Bevy, use `procedural_tilemaps_core` directly".

The 0.5.1 registry directory that was listed contains `README.md` and Rust sources. It contains no `LICENSE-MIT` or `LICENSE-APACHE` file. The license claim used here is the `license` field and the README's dual-license paragraph, confirmed by the crates.io API.

### 2. What algorithm the crate implements

`procedural_tilemaps_core-0.5.0/src/lib.rs` opens with:

> A library for 2D & 3D procedural generation with Model synthesis/Wave function Collapse.

`Generator` is documented as "Model synthesis/WFC generator" (`src/generator.rs`). The published 0.5.0 sources that were searched do not contain the strings `Gumin`, `Merrell`, or `AC-4`.

The upstream README that the fork credits does name the algorithm and its sources (`ghx_proc_gen` README):

> With Model synthesis/Wave function Collapse, **adjacency constraints** are provided as an input to the algorithm, and internally, a solver (AC-4 in this case), will try to generate a solution with satisfies those constraints.

> Models are just numbers in the core algorithm, and how you interpret them in the generator's results is up to you (3d objects, 2d sprites, texts, colors, ...).

That README's credits name Paul Merrell's Model Synthesis (https://paulmerrell.org/model-synthesis/) and Maxim Gumin's Wave Function Collapse (https://github.com/mxgmn/WaveFunctionCollapse). Its limitations section says that on contradiction "the generation restarts from the beginning" and points at backtracking and modifying-in-blocks as things this solver does not do.

The fork's code matches the restart behavior. `InternalGenerator::generate` (`src/generator/internal_generator.rs`) loops attempts. On `Failed`, it calls `reinitialize`, which draws a new `u64` from the current `StdRng` and resets the grid to a full superposition. There is no stack of collapsed choices to undo. A search of the core `src` tree found no `backtrack`.

What one attempt actually does, from that file:

- Each node starts with every model variant still allowed (`bitvec![1; ...]`).
- `initialize_supports_count` counts, per node, model, and direction, how many opposite-direction models the rules allow. A count of zero bans that model. Bans propagate.
- `select_model` picks one remaining model for the node chosen by the node heuristic.
- `propagate` pushes bans through neighbours. A node left with zero models returns `GeneratorError { node_index }`.

Gumin's README defines the algorithm the upstream claims as WFC. The overlapping model is local pattern similarity with an input bitmap. The numbered algorithm ends at a contradiction by stopping:

> In the first case return the output. In the second case finish the work without returning anything.

The same README's "Tilemap generation" section defines the simple tiled model as adjacency constraint propagation over a list of tiles, which is the shape of this crate (hand-authored sockets, not an input bitmap). Gumin's README discusses backtracking as something other authors have studied or added. It is not a step in the numbered algorithm above. The crate's retry-with-a-new-seed loop is an extra policy around that stop, described by the fork's own `RngMode` docs and by the ghx limitations section. It is not Gumin's overlapping-bitmap procedure, and the published fork does not cite him.

### 3. `RngMode`: `RandomSeed` is OS-backed; `Seeded` is the caller seed

`procedural_tilemaps_core-0.5.0/src/generator.rs`:

```rust
pub enum RngMode {
    /// The generator will use the given seed for its random source.
    Seeded(u64),
    /// The generator will use a random seed for its random source.
    ///
    /// The randomly generated seed can still be retrieved on the generator once created.
    #[default]
    RandomSeed,
}
```

The same doc comment says that on every failed generation the generator "will generate and use a new `u64` seed using the previous `u64` seed", and that if seed `s1` fails 14 times and succeeds on `s15`, then requesting generation with any of `s1` through `s15` "will give the exact same final successful result."

Construction (`InternalGenerator::new`):

```rust
let seed = match rng_mode {
    RngMode::Seeded(seed) => seed,
    RngMode::RandomSeed => rand::thread_rng().gen::<u64>(),
};
// ...
rng: StdRng::seed_from_u64(seed),
```

`RandomSeed` is not a constant inside the crate. `rand` 0.8.8 `src/rngs/thread.rs` documents `ThreadRng` as "automatically seeded from `OsRng`". `src/rngs/mod.rs` documents `OsRng` as "an interface to the operating system's random number source" and `thread_rng` as "a thread-local CSPRNG with periodic seeding from `OsRng`". The only `thread_rng` call in the core crate is that initial `u64`. Later draws, including retry seeds, use the `StdRng` field.

`Seeded(u64)` passes the caller value to `StdRng::seed_from_u64`. `rand_core` 0.6.4 implements `seed_from_u64` by expanding the `u64` with a PCG step into the PRNG seed bytes. That function does not read `OsRng`. `Generator::seed` returns `self.internal.seed` (`src/generator.rs`).

`GeneratorBuilder::new` defaults `rng_mode` to `RngMode::RandomSeed` (`src/generator/builder.rs`). `with_rng` replaces it.

`rand` 0.8.8 `src/rngs/std.rs` documents the generator the crate uses:

> The current algorithm used is the ChaCha block cipher with 12 rounds.

> The algorithm is deterministic but should not be considered reproducible due to dependence on configuration and possible replacement in future library versions. For a secure reproducible generator, we recommend use of the `rand_chacha` crate directly.

`src/rngs/mod.rs` repeats that `StdRng` "may change in any release and may be platform-dependent, therefore they should be considered **not reproducible**." In the 0.8.8 source that is locked here, `std.rs` imports `ChaCha12Rng` with no `cfg`. Cargo.lock pins `rand` 0.8.8 and `rand_chacha` 0.3.1. That pin is what "the same build" currently means for this RNG. A later lockfile that upgrades `rand` is, by rand's own docs, allowed to change `StdRng`.

`getrandom` 0.2.17, which `rand_core` 0.6.4 uses for `OsRng`, documents that `wasm32-unknown-unknown` "is not automatically supported" and that the `js` feature is what enables `Crypto.getRandomValues`. That matters for `RngMode::RandomSeed`, because that variant calls `thread_rng`. The `Seeded` path traced above does not call `thread_rng`. This note did not check whether this repo's Bevy WASM features enable `getrandom/js`.

### 4. Determinism once the seed, rules, grid, and heuristics are fixed

After `StdRng::seed_from_u64`, the draws found in the core generator are:

- Node choice. `NodeSelectionHeuristic::MinimumRemainingValue` walks nodes in index order and adds `MAX_NOISE_VALUE * rng.gen::<f32>()` with `MAX_NOISE_VALUE = 1E-2` (`src/generator/node_heuristic.rs`). Equal remaining-counts are broken by that noise. Counts that differ by 1 or more cannot be reordered by noise smaller than `0.01`.
- Model choice. `ModelSelectionHeuristic::WeightedProbability` builds a `WeightedIndex` over the still-possible models in ascending index order and samples it with `self.rng` (`select_model` in `internal_generator.rs`).
- The next retry seed. `reinitialize` does `let next_seed = self.rng.gen::<u64>()` and then `StdRng::seed_from_u64(next_seed)`.

`ModelSelectionHeuristic` has one variant, `WeightedProbability`. `NodeSelectionHeuristic` has `MinimumRemainingValue` (the builder default), `MinimumEntropy`, and `Random`. The workspace and the tutorial both pass `MinimumRemainingValue` and `WeightedProbability`.

Rules construction tries to keep adjacency lists stable. `ModelCollection::create_variations` says it iterates `ALL_MODEL_ROTATIONS` "to have a deterministic insertion order of model variations" rather than iterating the `HashSet` of allowed rotations. `Rules::new` says it uses a `BTreeSet` "because HashSet order is not deterministic." Socket compatibility is stored in a `Vec` updated in registration order and looked up by socket id (`SocketCollection`). The `HashSet` in `Rules::new` is a uniqueness filter; the push order follows those deterministic loops.

No `SystemTime`, frame clock, asset-load query, or entity id appears in the core generator. The Bevy plugin does not consult asset readiness before calling `generate_grid` (`simple_plugin.rs`). Model indices are chosen before sprites are spawned.

Two caveats are in the sources, not from a run of this repo:

- The `s1`…`s15` claim is the crate's documentation of the retry chain. The code implements that chain. This note did not execute two generations and compare grids.
- `rand`'s `StdRng` docs refuse a cross-version reproducibility promise. Same seed plus this lockfile is the case the ChaCha12 source supports. Same seed plus some future `rand` is a case those docs exclude.

`Generator::generate_grid` documents a further seed step: "If the generation is currently done or failed, calling this method will reinitialize the generator with the next seed before starting the generation." A second successful call is a different draw in the chain. `Generator::seed` after a success that needed retries is the seed of the attempt that succeeded (`internal.seed` is updated in `reinitialize` and left alone on success), which the `RngMode` docs say still reproduces that same final grid for unchanged rules.

### 5. Grid, node, wrapping, Z

`src/lib.rs`: "Our grid elements are called Nodes". `NodeIndex` is `GridIndex`.

`CartesianGrid` stores `size_x`, `size_y`, `size_z` and `looping_x`, `looping_y`, `looping_z` (`src/grid/cartesian/grid.rs`). `new_cartesian_3d(size_x, size_y, size_z, looping_x, looping_y, looping_z)` is the 3D constructor. Index layout (`index_from_coords`):

```text
x + y * size_x + z * size_x * size_y
```

`Cartesian3D` has six directions, `X±`, `Y±`, `Z±`, each with a one-cell delta (`src/grid/cartesian/coordinates.rs`). `Cartesian2D` exists and has four directions; the tutorial and this repo use the 3D constructor. `RulesBuilder::new_cartesian_3d` defaults the rotation axis to `Direction::YForward`. `with_rotation_axis` changes it. The tutorial and this repo pass `Direction::ZForward` so model rotations are in the XY plane.

A non-looping step off the grid is `None`. A looping step adds or subtracts the axis size once (`get_next_pos`). Neighbour checks use ±1, so that single correction covers adjacency. It is not a general modulo for a large delta.

Z is a grid axis in the solver. The integration README states the intended use: "Designed for layered 2D tile maps (Z layers handled by a 3D grid)." The tile-layers example "stacks multiple Z layers to render a top-down map while using Bevy's 2D camera." Render depth is separate: `NodesSpawner::with_z_offset_from_y` adds a Z translation from the node's Y so that a higher grid Y draws in front (`src/spawner.rs`).

### 6. Sockets, weights, and what a model is allowed to mean

`Socket` is "a contact point of a Model". "Relations between sockets are not defined on the socket nor on the model but rather in a `SocketCollection`" (`src/generator/socket.rs`). `add_connection` is symmetric: a connection from `a` to `b` also connects `b` to `a`. A socket is not compatible with itself until that connection is added. `SocketsCartesian3D::Simple` stores one socket on each of `x_pos`, `x_neg`, `z_pos`, `z_neg`, `y_pos`, `y_neg`. `Multiple` stores a list per face. `Mono` uses one socket on every face.

`ModelTemplate::with_weight` defaults to `DEFAULT_MODEL_WEIGHT`, which is `1.0`. A weight `<= 0` is replaced with `f32::MIN_POSITIVE`. The doc says the weight is used by `WeightedProbability` and by `MinimumEntropy`, and that every rotation of a template shares it.

`with_initial_nodes` / `with_initial_grid` pin specific nodes to specific model variants. Those pins are reapplied on every retry (`builder.rs`: "These nodes will be spawned when the generator reinitializes too"). A pin is a forced cell. It is not a path, a distance, or a goal predicate.

A search of `procedural_tilemaps_core-0.5.0/src` for jump, gravity, reachability, goal, and hazard terms found none. The ghx README's statement that models are numbers, and the interpretation is up to the caller, matches `ModelInstance`:

```rust
pub struct ModelInstance {
    pub model_index: ModelIndex,
    pub rotation: ModelRotation,
}
```

Void, solid, water, a fish, and a spike would each be a model index the caller chose. The solver checks face compatibility, weights, pins, and the heuristics. It does not check that a character can move from one model to another.

### 7. Bevy lifecycle: frames, failure, partial output, assets

`ProcGenSimplePlugin` (`bevy_procedural_tilemaps-0.5.1/src/simple_plugin.rs`):

> Plugin that runs every generator once per frame until a valid grid is produced, then spawns the generated nodes using the attached `NodesSpawner`.

It registers `register_new_generations` and `generate_and_spawn` in `Update`, chained. Each pending entity gets one `generation.generate_grid()` call per frame.

`DEFAULT_RETRY_COUNT` is `50` (`builder.rs`). `InternalGenerator::generate` loops `0..=retry_count`, so one `generate_grid` call is the current attempt plus `max_retry_count` further attempts. On `Err(GeneratorError)`, the plugin keeps the entity pending and the comment says "Generation failed for now, retry on the next frame." The plugin has no cross-frame cap. A rule set that never succeeds stays pending. Because a failed `generate` leaves status `Failed`, the next frame's `generate_grid` follows the documented path and continues the seed chain rather than drawing a new OS seed.

On `Ok`, the plugin despawns existing children and spawns every node. On `Err`, it does not spawn. The simple plugin does not attach a `QueuedObserver`. `GenerationUpdate` can be `Generated`, `Reinitializing(u64)`, or `Failed` (`src/generator/observer.rs`), and `QueuedStatefulObserver` clears its grid on reinitialize and on failure. Stepwise observation is `select_and_propagate`. The plugin does not call it. With the plugin as shipped, a half-solved grid is not spawned.

`generate_and_spawn` requires both `Generator` and `NodesSpawner`. An entity that has only a `Generator` is dropped from the pending list (`continue` without `still_pending.push`). The core `Generator::generate` / `generate_grid` methods do not take an asset server or a render world. The plugin's spawn path does.

`spawn_node` looks up `instance.model_index` in `ModelsAssets`. If the map has no entry, the function returns without spawning that node. The grid result and the spawned sprites can therefore differ when the asset map is incomplete. `ModelAsset.spawn_commands` is `fn(&mut EntityCommands)`, so the caller can add components when a sprite entity is spawned. The tutorial's early `components_spawner` text says the default is an empty closure. This note did not read the finished chapter's asset file for later components.

`Generator::to_grid_data` returns `Some(GridData<_, ModelInstance, _>)` only when status is `Done`. It returns `None` when status is `Ongoing` or `Failed`. `GridData::get` and `iter` expose the per-node `ModelInstance`. `CartesianGrid::pos_from_index` and `index_from_coords` map between index and `(x, y, z)`. That readout is model indices and rotations. It does not depend on sprite handles. The plugin does not insert the returned `GridData` as its own component; after success the state remains inside the `Generator` component, which the plugin leaves on the entity.

### 8. The tutorial's world, and the APIs it actually uses

The chapter 2 page says the result is "a procedurally generated game world with layered terrain, water bodies, and props." The finished `build_world` listing calls, in order, `build_dirt_layer`, `build_grass_layer`, `build_yellow_grass_layer`, `build_water_layer`, and `build_props_layer`. The page describes Z as stacked sheets: dirt at the base, then grass, yellow grass, water, and props. "Terrain" in this chapter means those tile layers and their edge tiles (grass corners, water shores), not a height field and not a side-view platform.

The page states the camera convention directly:

> `Direction::ZForward` means tiles rotate around the Z-axis (pointing toward/away from the screen), which makes sense for a 2D top-down view.

The integration snippet spawns `Camera2d` and sets the window resolution to `map_pixel_dimensions()`, with `resizable: false`. It says a 25×18 grid is 800×576 pixels and "the window size will match your grid dimensions." `with_z_offset_from_y(true)` is explained as painter's order for a top-down map ("tree at Y=10 appears in front of rock at Y=5"). The page does not describe a camera that follows the player, a goal, falling, or a window smaller than the map.

The page links https://github.com/jamesfebin/ImpatientProgrammerBevyRust (confirmed from the HTML `href`s). That repo's `chapter2/src/map/generate.rs` on `main` is the finished generator:

- `GRID_X = 25`, `GRID_Y = 18`, `GRID_Z = 5`
- `RulesBuilder::new_cartesian_3d` then `with_rotation_axis(Direction::ZForward)`
- `CartesianGrid::new_cartesian_3d(GRID_X, GRID_Y, GRID_Z, false, false, false)`
- `RngMode::RandomSeed`
- `NodeSelectionHeuristic::MinimumRemainingValue`
- `ModelSelectionHeuristic::WeightedProbability`
- `NodesSpawner::new(...).with_z_offset_from_y(true)`

The article's first `generate.rs` listing uses `GRID_Z = 1` and the same non-wrapping flags, then tells the reader to raise `GRID_Z` through 2, 3, 4, and 5 as layers are added. The article's wrapping commentary defines `(false, false, false)` as hard boundaries and names Minecraft and Terraria. It does not use those flags to make a side-view platform.

Chapter 1, which chapter 2 keeps as `PlayerPlugin`, moves the player with the four arrow keys at `MOVE_SPEED` 140 pixels per second (`chapter1/src/player.rs`, `move_player`). Facing is `Up`, `Left`, `Down`, `Right`. The file that was read has no jump and no gravity. `chapter1/src/main.rs` spawns `Camera2d` and no other camera.

The page's own account of failure disagrees with a backtracking solver, and also disagrees slightly with the library's retry seed:

> When we hit a dead end (no valid tiles for a cell), our implementation takes a simpler approach than Sudoku: instead of backtracking through previous choices, we restart with a fresh random seed (up to a retry limit).

> When we hit a dead end, instead of backtracking, we generate a new random seed and start over.

The code it tells the reader to call is `RngMode::RandomSeed`. In the library, the initial `u64` for that variant comes from `thread_rng`, and each retry `u64` is drawn from the generator's `StdRng`, not from a new OS draw. The article also says "`RngMode::RandomSeed` - Uses random seeds (same seed = same world every time)." The enum docs put that reproducibility on a known `u64` (`Seeded`, or the `u64` you read back from `Generator::seed`). Calling `RandomSeed` twice constructs two `thread_rng` draws. The shown chapter 2 generator never passes `RngMode::Seeded`.

The page's limitation list matches the library's inputs more closely than its "large lakes" sentence:

> No large-scale structure control - WFC focuses on tile compatibility, so it won't automatically create big patterns like "one large lake" or "mountain ranges".

> Can get stuck - Complex rules might lead to impossible situations where no valid tiles remain, requiring restarts.

The words "Pokemon" and "Pokémon" do not appear in the chapter 2 text that was searched, nor in the chapter 2 `generate.rs` that was fetched. The art credit on the page and in the crate README is George Bailey's "16x16 Game Assets" pack, CC-BY 4.0, on OpenGameArt.

### 9. APIs this repo calls

Named only so the library notes above can be tied to the call sites. This is not a review of `src/map/rules.rs`.

`src/map/generate.rs` calls `RulesBuilder::new_cartesian_3d`, `with_rotation_axis(Direction::ZForward)`, `CartesianGrid::new_cartesian_3d(GRID_X, GRID_Y, GRID_Z, true, false, false)` with `GRID_X = 25`, `GRID_Y = 18`, `GRID_Z = 2`, `GeneratorBuilder` with `RngMode::RandomSeed`, `NodeSelectionHeuristic::MinimumRemainingValue`, `ModelSelectionHeuristic::WeightedProbability`, and `NodesSpawner::new(...).with_z_offset_from_y(true)`. `src/map/mod.rs` adds `ProcGenSimplePlugin::<Cartesian3D, Sprite>::default()`.

Those are the same builder calls as chapter 2's `generate.rs`, with two different arguments: wrapping on X is `true` here and `false` in the tutorial and the author repo, and `GRID_Z` is `2` here and `5` in the author repo's finished file. `README.md` states that this generator "still uses `RngMode::RandomSeed`" and that "Nothing reads a seed from input or from the URL." The call site matches that sentence.

### 10. A platformer generator that does model the jump

Kept short. Smith et al., Launchpad (2011), abstract:

> Launchpad produces an impressive variety of levels which are all guaranteed to be playable.

The paper builds levels from "rhythm groups." A rhythm is a sequence of player actions, "move" and "jump," with hold times. Section IV.B, "Physics Constraints," says the geometry grammar consumes "a set of physical constraints" from a ballistics model: avatar size, maximum speed, initial jump velocity, and jump height for different hold times. "In doing so, this guarantees that all levels are fully playable." Moving platforms, gaps, and spikes are components of that model. The paper's avatar model is "control over the avatar's horizontal movement, and limited control over vertical movement through jumping."

That guarantee is about Launchpad's grammar and its physics model. It is not a property of socket WFC. Launchpad's related-work section also points at Joris Dormans, "Adventures in level design: Generating missions and spaces for action adventure games," Workshop on Procedural Content Generation in Games, 2010, as a two-layer grammar (mission, then space). That paper was not opened. The citation is recorded here only as Launchpad's bibliography entry.

The ghx README, for the algorithm this crate descends from, states the complementary limit: a contradiction restarts the whole grid, and large outputs are a problem. Gumin's simple tiled model, as defined in his README, propagates adjacency. It does not take a jump velocity.

## Not established

- Two runs with the same `Seeded` value were not executed, on native or on `wasm32`. The retry-chain claim `s1` through `s15` is the crate's documentation plus the `reinitialize` code, not a measured grid.
- Bit-identical `StdRng` output between this Windows host and a WASM build was not measured. `rand` 0.8.8's `std.rs` selects ChaCha12 with no platform `cfg`, and the same crate's module docs still say `StdRng` should not be treated as reproducible across versions or configurations.
- Whether this repo's Bevy WASM setup enables `getrandom` 0.2 `js` was not checked. That feature is required by `getrandom`'s docs for `OsRng` on `wasm32-unknown-unknown`. The `Seeded` call path does not use `OsRng`.
- Bevy 0.20 query order, if several generators were registered in one frame, was not verified. The core solver does not read entity ids. The plugin processes `PendingGenerations` in registration order. Chapter 2 and `setup_generator` spawn one generator.
- The `AC-4` label appears in the ghx README and does not appear in the 0.5.0 sources that were searched. The fork's propagate loop is support counts and bans. It was not matched line-by-line to a published AC-4 listing.
- Paul Merrell's thesis and the Model Synthesis page were not opened. They are credits and links in the ghx README.
- Dormans 2010 was not opened. The Launchpad PDF's reference `[23]` is the source for that bibliographic line.
- The MIT and Apache license texts were not read. The published 0.5.1 directory that was listed has no `LICENSE-*` files.
- docs.rs HTML was not fetched. The registry sources are the text rustdoc would render for these versions.
- `src/map/rules.rs` was not read. The README's "solid base layer" and "one-tile-tall platform strips" remain that file's description of the current code.
- The finished chapter 2 asset and rules files were not read, except `generate.rs` and the article's `build_world` call list. Whether those tiles attach gameplay components is unverified.
- Whether weighted local choice actually yields the "large lakes" the chapter 2 prose mentions was not tested. The implemented mechanism is `WeightedIndex` over models that survive adjacency.
- Boris The Brave's "Model Synthesis and Modifying in Blocks," linked from the ghx limitations section, was not opened.

## Implications for a later spec

Facts that spec has to respect. This is not the spec.

1. Reproducibility from a URL seed is `RngMode::Seeded(u64)` (or a `u64` previously read from `Generator::seed` and passed back as `Seeded`). `RngMode::RandomSeed`, which `setup_generator` and the chapter 2 generator both use, takes the first `u64` from `thread_rng` / `OsRng`. That is a second entropy source relative to a URL parameter. The builder default is `RandomSeed`.

2. "The same build" includes this lockfile's `rand` 0.8.8 / `rand_chacha` 0.3.1, because those crates document `StdRng` as replaceable. The README already says a link is only for the generator that produced it. The generator, for this library, is the rules, the grid sizes, the three wrapping flags, the rotation axis, the node and model heuristics, the initial pins, `max_retry_count`, and the RNG implementation. Changing any of those is a different generator. The crate itself documents that the successful grid is tied to that configuration along the whole retry chain, not only to the first `u64`.

3. `Generator::seed` after a successful `generate_grid` is the attempt that succeeded. The crate documents that this `u64` and the original `u64` produce the same final grid when the rest of the generator is unchanged. A second call to `generate_grid` after `Done` advances the chain. The plugin stops calling it after success by removing the entity from `PendingGenerations`. Another system that calls `generate_grid` again does not keep the same grid.

4. Failure is a normal outcome. One `generate_grid` performs `max_retry_count + 1` attempts (`0..=retry_count`, default 50). The plugin then continues on later frames with no cap. A seed does not imply that a finished grid exists. On failure the plugin spawns nothing. `to_grid_data` is `None` until status is `Done`.

5. The value a gameplay system can read without sprites is `ModelInstance { model_index, rotation }` from `Generator::to_grid_data`, indexed by `x + y * size_x + z * size_x * size_y`. The library has no solid, empty, goal, spike, or moving-platform type. `spawn_node` skips a model index that is missing from `ModelsAssets`, so spawned entities are not a complete copy of the grid unless the asset map is complete.

6. Constraints the solver will enforce are face sockets, weights, and pinned cells (`with_initial_nodes`). They are reapplied on every retry. Jump distance, gravity, reachability, a goal cell, and hazards are not inputs. Z is a third grid axis. The chapter 2 model uses it as stacked top-down sheets, with a window sized to the whole 25×18 map and a player that walks on four arrows. The README requires a platformer that can be larger than the window, a following camera, a goal, falling as lost progress, and later spikes and moving platforms, with combat, enemies, and score excluded.

7. Launchpad (Smith et al., 2011) is a published platformer generator that makes playability a consequence of a jump model and a rhythm grammar. Socket WFC, as defined by Gumin's tiled model and as implemented here, does not have that input. A spec that wants "reaching the goal is possible" has to get that guarantee from somewhere other than `generate_grid`'s `Ok`.

8. `README.md` keeps custom physics in `src/physics` and says not to replace it with a physics crate. `AGENTS.md` requires the work to stay teachable, one slice at a time, with tests before the body. The library's plugin hides the attempt loop inside `Update` and communicates a finished grid by spawning sprites. A spec that treats that plugin as the only place the level exists leaves the `ModelInstance` grid unread, which is the representation the core crate actually computes.
