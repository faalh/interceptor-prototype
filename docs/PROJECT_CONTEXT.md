# Flight prototype · Session handoff

December 22, 2026 · [Source baseline](https://github.com/faalh/interceptor-prototype/tree/1d5a73e2d5fe2343d6bd06a3590a9b5c70b24e35) · [Decisions](ARCHITECTURE_DECISIONS.md) · [Roadmap](ROADMAP.md)

## Resume here

Start with the engine output contract. Given the partial burn in ADR-012, how should the ship obtain the impulse and first temporal moment when telemetry already says Off?

- Returning the output from a successful step ties it to the call and avoids retaining stale data.
- Returning unit on success and exposing the previous interval through a query requires defining behavior before the first step, after errors and after a second step.

Agree on delivery and error semantics before writing the FSM exercise. Derive the motion equations with Denis before implementing integration. Check the latest master, source and test results first. The old handoff about time acceleration is deferred.

## What exists at the baseline

- The Rust prototype uses three-dimensional `Vec3` kinematics. `Vec2` remains available for projections. The December 19 migration plan is complete for vectors.
- `ShipState` owns the engine, tank and separate `EngineControl`. `ThrustCommand` currently lives in `engine_control.rs` and validates direction and throttle. The engine still calculates vector forces.
- `advance` uses mass at the beginning of each step. `burn_engine` preflights the entire full-throttle maneuver and integrates in substeps of at most 0.1 s. Preserve rejection without partial motion and the exact empty-tank regression.
- Private `execute_burn` is unfinished. It computes a throttle-adjusted rate but still uses nominal consumption on intermediate substeps. Preserve this work during mechanical changes.
- `SimulationWorld::step` uses seconds as `f64` and advances ships with zero force. There is no `ShipState::step` yet. The duration migration, engine FSM, telemetry, moment integration and Bevy interface remain pending.

This is a source review. No fresh Cargo results were recorded during the documentation update.

## Open decisions

1. How should the interval output be delivered? Which errors can a step or control request return?
2. Which fields represent requested and actual operation? Should switching supplies after depletion require another start command?
3. Where do performance and delta-v calculations belong? Should the public all-or-nothing burn helper survive consolidation?
4. When multiple consumers share propellant, should withdrawal be coordinated? How should the world avoid partial advancement if one ship fails?
5. What are the final telemetry and command types? Keep the engine independent of spatial direction.

## Return points

Keep the first playable goal small. Manually rendezvous with a moving target and match velocity. Defer combat until flight is complete. Revisit long-distance travel, time acceleration, prediction accuracy and [return reserves](RETURN_DELTA_V.md) separately. Thermal limits, multiple working fluids, rotation and global scheduling do not expand this milestone.
