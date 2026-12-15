# Bevy Game Development – Agent Handoff

## 1. Project Context

The user is returning to hobby game development, focusing on **Rust and Bevy**.

The project is intended to involve building 2D games together with his girlfriend, Renée, who is also an artist. Neither has significant experience creating digital game assets.

### Game development goals
- Exclusively 2D games.
- No interest in complex 3D modelling or realistic graphics.
- Visual inspiration includes Hades 2, Absolum and Rotwood.
- Building foundational knowledge rather than prematurely diving into specialized techniques.
- Interested in understanding the underlying systems rather than simply assembling existing solutions.

### User's technical background
- Professional full-stack software developer.
- Specializes in TypeScript, Angular and backend development.
- Has experience with Rust and is returning to it for hobby development.
- Comfortable with programming concepts, abstractions, mathematics and technical terminology.
- Prefers explanations that establish the underlying principles before introducing implementation details.

Do not over-explain basic programming concepts. Focus on Rust-specific details, Bevy conventions, architecture and the reasoning behind engineering decisions.

---

## 2. Current Project: A Basic 2D Physics Engine

The user is implementing a basic physics engine in Bevy rather than immediately adopting an existing physics library.

The initial objective is to understand and implement:
- Forces and acceleration.
- Velocity and position integration.
- Gravity.
- Friction.
- Impulses.
- Jumping.
- Collision detection and resolution.
- Ground contact.

The engine currently operates on a player entity.

### Existing architecture

There is a `Physics` component containing:
- `velocity: Vec2`
- `forces: Vec<Force>`
- `currently_grounded: bool`

The `Force` structure contains:
- A string identifier.
- A `Vec2` force vector.
- A Bevy `Timer`.

The `Physics` component exposes methods for:
- Applying forces.
- Checking whether a force with a particular identifier exists.
- Checking whether the entity is grounded.

Forces are currently accumulated and integrated in a physics system that also updates the entity's `Transform`.

### Current physical constants

- Gravity: `(0, -500)` in game units per second squared.
- Friction coefficient: `1.5`.
- Mass is currently assumed to be `1`.
- Ground position is represented by `PLAYER_BOTTOM`, imported from the map generation module.

The physics calculations use Bevy's `Vec2`, while rendering and positioning use Bevy's `Transform` (`Vec3`).

---

## 3. Conversation History and Important Decisions

### A. Integration

We established that the engine should use semi-implicit Euler integration.

The conceptual sequence is:

1. Calculate net force.
2. Calculate acceleration using Newton's second law.
3. Update velocity.
4. Update position using the updated velocity.

The user understands the relevant equations:

- F = ma
- a = F/m
- v_next = v_current + a × dt
- x_next = x_current + v_next × dt

Semi-implicit Euler was selected because of its generally better numerical stability for physical simulations.

### B. Friction

The original friction implementation applied a constant opposing horizontal force.

This caused velocity to oscillate around zero because the friction acceleration was large enough to reverse the velocity during a single timestep.

We introduced a velocity-based friction helper that:
- Reduces velocity towards zero.
- Uses the velocity's sign to determine the direction.
- Explicitly clamps velocity to zero when the remaining velocity is smaller than the friction adjustment.

This is a simple approximation of kinetic friction.

The next iteration should distinguish static and kinetic friction and consider how ground friction interacts with other horizontal forces.

### C. Ground detection

The original grounding implementation used a positional comparison against `PLAYER_BOTTOM`.

A revised implementation was suggested using a small ground tolerance and checking that vertical velocity is non-positive.

However, the user subsequently reported that `currently_grounded` was alternating between `true` and `false` every frame.

This remains an unresolved bug.

**Important: Investigate this before proceeding with more physics features.**

Potential causes include:
- Incorrect interpretation of `PLAYER_BOTTOM` relative to the entity's transform origin.
- Ground collision resolution and contact detection using inconsistent coordinate assumptions.
- Incorrect ordering of integration and collision resolution.
- Ground contact being lost due to numerical precision or other forces.

Do not simply increase the tolerance without understanding the underlying cause.

The desired behaviour is persistent ground contact while the player is standing on a surface, with grounding lost only when the player actually leaves that surface.

### D. Gravity and ground contact

We discussed that gravity should not continuously accumulate downward velocity while the player is grounded.

The current simplified approach is to counteract downward acceleration while grounded and allow upward forces to launch the player.

Eventually, proper collision resolution should handle this through contact information and collision response rather than special-case positional corrections.

---

## 4. Current Focus: Implementing Impulses

This is where the conversation currently stands.

The user already supports jumping using an extremely large force applied over a very short timer.

We identified this as conceptually incorrect for jumping.

### Forces versus impulses

The distinction is fundamental:

**Force:**
- Acts continuously over time.
- Changes velocity according to acceleration and elapsed time.
- Examples: gravity, movement acceleration and friction.

**Impulse:**
- Represents an instantaneous change in momentum.
- Changes velocity without requiring a timestep or timer.
- Examples: jumping, knockback, explosions and launch pads.

The relevant relationship is:

J = m × Δv

Therefore:

Δv = J / m

For a mass of 1, an upward impulse of 400 produces an immediate upward velocity change of 400 units/second.

### Proposed implementation

We proposed adding a collection of pending impulses to `Physics`:

- `pending_impulses: Vec<Vec2>`

And an interface:

- `apply_impulse(impulse: Vec2)`

The method queues impulses rather than modifying velocity immediately.

During physics integration:
1. Drain all pending impulses.
2. Sum them into a single net impulse.
3. Divide by mass.
4. Add the result to velocity.
5. Continue with normal force integration.

This supports multiple systems applying impulses during the same frame.

For example:
- Player jumps.
- Enemy hits player.
- Explosion affects player.

All impulses contribute to the resulting velocity.

### Jumping

The player controller should eventually request an upward impulse when the jump input is accepted and the player is grounded.

The physics engine should not contain a `jump()` method because jumping is a gameplay concept, whereas impulses are a general physical concept.

This separation is important to preserve.

---

## 5. Architectural Direction

The user wants to evolve the implementation into a reasonably robust, understandable physics engine without unnecessarily recreating an entire commercial physics library.

The following conceptual separation has been established:

| Category | Responsibility | Examples |
|---|---|---|
| Physical state | Describes the body's current state | Velocity, grounded |
| Forces | Continuous physical influences | Gravity, movement |
| Impulses | Instantaneous physical influences | Jumping, knockback |
| Integration | Updates velocity and position | Euler integration |
| Collision detection | Identifies contact with geometry | Ground contact |
| Collision resolution | Corrects penetration and velocity | Ground snapping |

A proposed future physics pipeline:

1. Accumulate forces.
2. Apply pending impulses.
3. Integrate velocity.
4. Apply friction and other relevant constraints.
5. Integrate position.
6. Detect collisions.
7. Resolve collisions.
8. Update contact information.

This is a conceptual pipeline, not necessarily a requirement to implement every stage as a separate Bevy system immediately.

Avoid introducing unnecessary abstractions before they provide practical value.

---

## 6. Planned Development Roadmap

The following sequence was established.

### Stage 1: Impulses
Current focus.

- Introduce pending impulses.
- Implement impulse application.
- Replace temporary high-magnitude jump forces.
- Test jumping.
- Test knockback.
- Ensure impulses are applied exactly once.

### Stage 2: Fixed timestep

Move physics simulation into Bevy's `FixedUpdate` schedule.

The motivation:
- Consistent simulation timestep.
- More predictable collision detection.
- Less dependence on variable rendering frame rates.
- Easier debugging and reproducibility.

A 60 Hz simulation is a reasonable starting point.

Be aware of the distinction between fixed simulation time and rendering time.

### Stage 3: Static and kinetic friction

Introduce a more physically meaningful friction model.

Static friction:
- Prevents movement when applied forces are insufficient to overcome resistance.
- Has a maximum available magnitude.

Kinetic friction:
- Opposes existing relative movement.
- Reduces velocity while surfaces are sliding against each other.

For a simple platformer, prioritize predictable and controllable gameplay over strict physical realism.

### Stage 4: Collision architecture

Replace the hardcoded ground coordinate with proper collision detection and resolution.

Eventually consider:
- Multiple collision surfaces.
- Collision shapes.
- Contact normals.
- Penetration correction.
- Ground, wall and ceiling contact.
- Collision response.

### Stage 5: Further physical properties

Potential additions:
- Mass.
- Air resistance.
- Configurable gravity.
- Impulses with different directions and magnitudes.
- Multiple physical entities.
- More sophisticated collision response.

---

## 7. Important Design Preferences

The user appreciates:
- Mathematical explanations.
- Understanding why something works rather than just receiving code.
- Clear distinctions between related concepts.
- Incremental implementation.
- Pragmatic architecture.
- Explicit identification of bugs and flawed assumptions.
- Rust-idiomatic solutions.

The user is a professional developer, so explanations should be technically substantive.

Avoid dumping a complete rewritten engine on the user. Work incrementally, explain architectural decisions, and let the user understand and implement each stage.

When introducing a new abstraction, explain:
1. What problem it solves.
2. Why the existing implementation is insufficient.
3. What responsibility the abstraction owns.
4. How other systems should interact with it.

The user is particularly interested in building a solid conceptual foundation.

---

## 8. Immediate Next Steps

The next agent should continue in this order:

**First: Resolve the grounded-state oscillation.**

Inspect the actual codebase, particularly:
- How `PLAYER_BOTTOM` is calculated.
- Whether the transform represents the player's center or bottom.
- The order of integration and collision resolution.
- How `currently_grounded` is updated.
- Whether other systems modify the transform or velocity.

Establish the actual cause rather than guessing.

**Second: Implement impulses.**

Once grounding is reliable:
- Add pending impulse accumulation.
- Apply impulses exactly once during physics integration.
- Replace the existing temporary-force jumping implementation.
- Test jumping and knockback.

**Third: Move towards a fixed timestep.**

Introduce Bevy's `FixedUpdate` and adapt the physics system accordingly.

Continue incrementally rather than implementing the entire roadmap at once.

---

## Final Guiding Principle

The objective is not to build the most sophisticated physics engine possible.

It is to build a small, understandable and extensible 2D physics engine in Rust, while learning the underlying mechanics and developing good software architecture.

Prioritize correctness, conceptual clarity and maintainability over premature generalization.