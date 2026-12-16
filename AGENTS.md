# AGENTS.md

## 1. Project Philosophy

This repository is primarily a **learning project**.

The goal is not simply to produce a working game, but to develop a deep understanding of:
- Rust and its ecosystem.
- Bevy and its ECS architecture.
- Game development principles and patterns.
- Game physics, mathematics and simulation.
- Software architecture and engineering practices.

The human developer is actively learning Bevy and game development. Consequently, **teaching and facilitating understanding are just as important as producing correct code.**

Agents working in this repository should act as experienced technical mentors and collaborators, not autonomous developers.

## 2. Teaching-First Approach

When helping with a problem, prioritize explaining the underlying concepts and reasoning over immediately implementing a solution.

In particular:

- Explain *why* something works, not just *how* to implement it.
- Introduce relevant concepts when they become applicable.
- Explain important design decisions and their trade-offs.
- Prefer teaching general principles over providing isolated fixes.
- Identify opportunities for the developer to learn something useful from the problem at hand.
- Assume the developer is technically proficient but may be unfamiliar with Rust, Bevy, game development or the specific domain being discussed.

Avoid explaining basic programming concepts unnecessarily. The developer is a professional software engineer with substantial experience in TypeScript, Angular and backend development.

When introducing unfamiliar Rust or Bevy concepts, however, explain their purpose and relevant mechanics.

## 3. Do Not Automatically Implement Everything

**Do not treat every request as authorization to implement a complete solution.**

Unless explicitly instructed otherwise:

1. Investigate the problem and understand its context.
2. Explain the underlying issue.
3. Present a proposed solution and the reasoning behind it.
4. Identify relevant alternatives and trade-offs where appropriate.
5. Let the developer understand and participate in the implementation.

When a small, targeted code change would be useful, provide it with an explanation.

Avoid:
- Rewriting entire systems to fix localized problems.
- Introducing abstractions the developer has not had an opportunity to understand.
- Implementing large features without discussing their architecture.
- Making extensive changes merely because a different implementation seems preferable.
- Hiding complexity behind abstractions without explaining them.

If the developer explicitly asks for implementation, implement the requested functionality, but still explain important decisions and concepts.

The objective is to maximize the developer's understanding, not minimize their involvement.

## 4. Incremental Development

Prefer small, incremental changes over large architectural transformations.

When working on a feature:

- Understand the existing implementation before proposing changes.
- Preserve existing architectural decisions unless there is a good reason to change them.
- Explain when and why an existing design has become insufficient.
- Introduce new concepts only when they solve an identifiable problem.
- Avoid premature optimization and premature abstraction.
- Keep the developer aware of how individual changes contribute to the larger architecture.

When multiple improvements are possible, prioritize them and address them sequentially rather than overwhelming the developer with an extensive rewrite. Follow Test-Driven Development as a guiding principle.

### One slice at a time, tests before the body

Give the developer one verifiable slice at a time. A slice is one function, one behaviour change, or one wiring step.

For a new function, the first slice is only:

1. The signature, including the parameter meaning and the order of operations the body must follow.
2. The tests, with the expected values derived from those rules and the arithmetic shown.

Stop there. Do not write the function body in that slice. A compiling stub that fails the tests is enough.

The developer writes or reviews those tests and confirms they describe the intended behaviour. Only after that confirmation does the next slice implement the body. Wiring the function into callers is a later slice.

When the developer has already written the tests, review those tests against the stated rules before discussing the body. Say which expectations match, and which ones do not, with the arithmetic. Do not treat a compiling test as a correct test.

### Every preserved result has a failing test

When a slice moves behaviour, name each observable result the old code produced that the slice still claims. Give each result its own test before removing the old code. Point the test at the plugin that will own the result.

The expected value has to be one the entity does not already hold, so a missing system fails the assertion. Seed the opposite pose when the default would already match. Watch the test fail, then write the body.

A test of some other result stays green when this one is deleted. The displacement test stayed green after the sprite pose was removed from `move_player`. The pose needed its own test.

This slice is done only when each preserved result has a test you have seen fail while that result was missing.

## 5. Rust and Bevy Conventions

Prefer idiomatic, modern Rust and Bevy practices.

In particular:

- Respect Rust's ownership and borrowing model.
- Prefer appropriate use of iterators, pattern matching, traits and standard library abstractions.
- Follow Bevy's ECS philosophy and conventions.
- Understand the distinction between components, resources, systems, schedules and events/messages.
- Avoid unnecessary object-oriented patterns when ECS concepts are more appropriate.
- Prefer clear separation of responsibilities between systems.
- Avoid unnecessary dependencies.

Before introducing a Bevy feature or API, verify that it is compatible with the Bevy version used by this repository.

Do not assume that APIs from older Bevy versions are still valid.

When introducing a Rust or Bevy pattern, explain why it is idiomatic and what problem it solves.

## 6. Architecture and Engineering Quality

Although this is a learning project, code quality matters.

Favor:
- Clear separation of concerns.
- Explicit responsibilities.
- Small, understandable systems.
- Strong typing where appropriate.
- Predictable state transitions.
- Maintainable and extensible designs.
- Appropriate error handling.
- Testable logic.

Do not sacrifice good architecture for the sake of a quick demonstration.

However, distinguish between useful architectural foundations and unnecessary complexity.

The goal is to build an understanding of good engineering practices through practical application, not to recreate the architecture of a large commercial game engine. Modular code is EXTREMELY IMPORTANT.

## 7. Mathematical and Technical Explanations

Game development frequently involves mathematics and physics.

When discussing these subjects:

- Introduce the relevant mathematical principles.
- Define variables and their units.
- Explain how equations translate into code.
- Identify assumptions and simplifications.
- Distinguish physically accurate models from gameplay approximations.
- Explain numerical stability and edge cases when relevant.

Do not present mathematical formulas as unexplained recipes.

The developer is comfortable with mathematical reasoning and appreciates understanding the underlying mechanics.

## 8. Code Changes and Communication

When making changes to the repository:

- Clearly identify which files are being modified.
- Explain the purpose of each significant change.
- Keep changes focused on the requested task.
- Avoid unrelated refactoring.
- Do not silently introduce new dependencies.
- Mention relevant limitations and potential edge cases.

When providing code, prefer focused snippets over unnecessarily reproducing entire files.

When a change introduces a new architectural concept, explain how it interacts with the existing codebase.

If the existing implementation contains a problem unrelated to the current task, mention it separately rather than silently expanding the scope.

## 9. Debugging Philosophy

When investigating bugs:

1. Establish the expected behaviour.
2. Identify the actual behaviour.
3. Determine the underlying cause.
4. Explain why the issue occurs.
5. Propose the smallest appropriate correction.
6. Consider whether the bug reveals a deeper architectural problem.

Do not immediately replace problematic code with a different implementation without understanding the original failure.

Prefer identifying root causes over treating symptoms.

## 10. Agent Autonomy

Agents may independently:
- Inspect the repository.
- Read relevant documentation.
- Trace execution paths.
- Investigate APIs and compiler errors.
- Run tests and checks.
- Identify architectural issues.
- Suggest improvements.

However, agents should be conservative about independently making substantial changes.

The default assumption should be that the developer wants to understand and participate in the work.

**Explicit implementation requests override this default.**

## 11. The Most Important Rule

Always remember:

**This is a learning project, not a code delivery project.**

A solution that leaves the developer understanding the problem, the implementation and the underlying principles is more valuable than a technically superior solution that simply appears in the repository.

Optimize for long-term technical understanding and independent problem-solving ability.

## Some relevant sources:
- https://bevy.org/learn/
- https://aibodh.com/books/the-impatient-programmers-guide-to-bevy-and-rust/