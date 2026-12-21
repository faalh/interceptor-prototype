# Flight prototype · Learning and implementation plan

[Start here](PROJECT_CONTEXT.md) · [Propulsion decisions](ARCHITECTURE_DECISIONS.md)

Denis writes the learning exercises. Introduce each Rust concept first, compare it with Go where useful, then specify a small task with a checkable outcome. Preserve useful regression tests. This plan does not authorize implementation.

## 1. Engine boundary and state

1. Decide how the ship retrieves the previous interval's contribution. Use the partial-burn example to test both proposed APIs.
2. Agree on the public control, telemetry and error contracts. Review the mechanical task below separately.
3. **First Rust exercise.** Model Off with a shutdown reason and Running with the agreed operating data. Learn data-carrying enums, exhaustive matching and manual `Default`. Verify that a new engine starts off with the initial reason.
4. Implement command transitions and a telemetry snapshot. Practice borrowing and ownership. Verify commanded shutdown and the difference between requested and actual operation.

## 2. Propulsion physics

Derive impulse and the first temporal moment together from constant-acceleration kinematics. Introduce definite integrals as accumulation, explain dimensions and check ADR-012 by hand. Then implement the scalar output and engine step. Verify off operation and depletion partway through a step.

## 3. Spacecraft dynamics

Borrow the engine and selected tank independently. Integrate with pre-withdrawal mass and a fixed unit direction per substep. Connect `ShipState::step` to the world after deciding error behavior. Consolidate legacy burn calculations without losing existing regression coverage. Compare a full-throttle run with the previous model before removing any duplicate path.

## 4. Local time

Follow ADR-007 for new time interfaces. Migrate remaining time representations separately. Add a fixed-step clock, pause and acceleration. Check that rendering frequency does not change integrated flight time.

## 5. Playable rendezvous

Introduce a moving target and player commands. Build a Bevy navigation view with pan, zoom, thrust and velocity vectors. Check that the player can close distance and match velocity. Agree on numerical success tolerances before evaluating the milestone.

## Proposed agent task · Extract the spacecraft thrust command

**Status.** Awaiting separate assignment. This is a preparatory move only.

- Move `ThrustCommand`, its implementation and its four validation and normalization tests from `src/simulation/engine_control.rs` to `src/simulation/thrust_command.rs`. Register the module in `src/simulation.rs`. Update affected imports and preserve the old public import path with a re-export during migration.
- Keep the existing `EngineControl` representation, validation, equations, evaluation order, unfinished `execute_burn` and warnings intact. No FSM, time migration, integration changes, dependencies or unrelated edits.
- Follow [repository checks](../AGENTS.md). Compare baseline and final test counts and warnings. Confirm all tests pass, no new warnings appear and only the extraction and necessary imports changed. Submit the refactor for review separately.

Later candidates for delegation include mechanical test adaptations and time-type migration once their contracts are settled.
