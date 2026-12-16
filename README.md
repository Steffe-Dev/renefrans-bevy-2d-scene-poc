# renefrans-bevy-2d-scene-poc

This repository is a learning project. The point is to learn Bevy and the fundamentals of 2D game development, not to assemble a finished game as quickly as possible.

The game being built is a small platformer. The player moves to a target. In the final presentation that is a cat going to a fish. Placeholder art is fine until then.

Bevy 0.20, `bevy_procedural_tilemaps` 0.5, nightly toolchain. This file is direction, not a setup guide.

## The game

Every level is generated from a seed. The same seed and the same build must produce the same level. All randomness in generation has to come from that seed. A shared link cannot replay a map if some other random source can change it.

The level may be larger than the window, and the camera follows the player. The window matching the whole map is a current limit, not the target.

Reaching the goal wins. Missing a jump simply means falling and losing progress, hitting a hazard respawns the player. Restarting keeps the same seed.

Spikes and moving platforms are in scope later. Combat, enemies, and score are not. Do not add them, and do not design level rules around them.

## Sharing a level

The intended release is a WASM build on the web. The seed is a query parameter, so copying the URL shares the level.

A link is guaranteed only for the generator that produced it. Changing generation rules can change what an old seed builds. Do not add a second, hidden source of randomness.

## What is already built

This is the current state of the code, not a spec. If it disagrees with the code, the code wins.

- Custom physics lives in `src/physics` and is driven by movement in `src/characters`. Do not replace it with a physics crate. That code exists to learn forces, integration, and collision.
- The map in `src/map` is wave-function-collapse terrain from `bevy_procedural_tilemaps`: a solid base layer, and one-tile-tall platform strips on the layer above. The generator still uses `RngMode::RandomSeed`. Nothing reads a seed from input or from the URL.
- Characters spawn, move, switch, and animate from a RON config. There is no goal entity, no hazards, no follow camera, no WASM target, and no query-param seed.

## How to work in this repo

Read [AGENTS.md](AGENTS.md) before changing code. It is the working agreement: teach first, change one slice at a time, and write tests before the body.

Prefer the next slice that moves the loop forward: seed, then level, then reach the goal. Do not widen the game while the physics and the generator are still the thing being learned.
