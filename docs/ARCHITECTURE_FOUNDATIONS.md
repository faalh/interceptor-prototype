# Architecture decisions · Flight foundations

English edition of the [December 19 record](archive/2026-12-19/ARCHITECTURE_DECISIONS_2026-12-19.md). The original predates the cruise and combat balance discussion. Decision status describes design intent. Consult the current handoff for implementation progress.

## ADR-001 · Test gameplay assumptions first

**Accepted.** Determine whether issuing spacecraft commands is enjoyable, whether physics creates meaningful tactical choices and whether the combat concept works. Favor work that brings the first playtest closer. Accept deliberate technical debt when removal costs are manageable.

For each idea, identify the captain's choice, implementation cost and cost of revisiting it later. Classify it as implement, account for, defer or reject.

## ADR-002 · Complete flight before combat

**Accepted.** Start combat implementation only after completing the flight stage.

1. Flight includes multiple ships, variable-mass translation, propellant consumption, direction and throttle control, pause, time acceleration and a Bevy navigation map with pan, zoom, velocity and thrust vectors. The player must manually rendezvous with a moving target and match velocity. Numerical success tolerances remain open.
2. Select combat mechanics based on flight results. At the transition, continue, reconsider the concept or end development.

Global simulation, economics, gravity, rotation, collisions and weapons fall outside stage one. Discussing constraints of future mechanics is allowed.

## ADR-003 · Dimensions and migration

**Accepted.** Translational physics uses three dimensions. Initial scenarios and controls stay in XY. With zero initial z position and velocity and no force along Z, movement remains planar. Players use two-dimensional projections. Spatial rotation is deferred. A three-dimensional cockpit is optional.

The original migration plan assigned the mechanical move to a custom `Vec3` with `f64` components to an agent after numeric types were selected. Retain `Vec2` for projections. Preserve planar scenarios, test nonzero Z and pass Cargo checks. Keep algorithm changes, engine redesign, new step methods and dependencies separate.

## ADR-004 · Simulation and presentation

**Accepted.** The simulation runs headlessly without Bevy. A projection maps physical coordinates to two-dimensional instrument data. Switching projections preserves the world state. The navigation interface stays independent of the display surface, including a possible screen in a three-dimensional cockpit. Bevy handles input and visualization. Formal MVC and separate crates are optional.

## ADR-005 · Physical quantities

**Accepted for the prototype.** Use SI units and `f64` for physics. Normalize direction vectors and represent propellant mass continuously. Measure performance before changing numerical representations for optimization.

| Quantity | Representation |
| --- | --- |
| Position, velocity, acceleration, force | `f64` components in m, m/s, m/s² and N |
| Ship mass and propellant inventory | `f64` in kg |
| Mass flow rate | `f64` in kg/s |
| Throttle | Dimensionless `f64` in (0, 1] for active commands. Use Off for shutdown. |
| Time in equations | `f64` in seconds |
| Angles once rotation is introduced | Radians |

Check accumulation of small displacement errors when introducing global coordinates. Define commodity rounding rules with the economy.

## ADR-006 · Local and global coordinates

**Accepted.** Both prototype stages use only a local inertial frame. Defer global coordinates and orbits until world simulation. The intended hybrid model allows multiple local regions.

Preserve physical continuity across frames. Future local regions retain gravity. For parallel, nonrotating axes, transform position and velocity relative to the origin. For a freely falling origin, subtract its acceleration from the object's acceleration. Differential gravitational acceleration remains. The specific frame for gravity remains open.

The motion algorithm, reference frame and visualization scale can be selected independently.

## ADR-007 · Local simulation time

**Accepted.** Represent elapsed simulation time and step durations with `std::time::Duration`. Convert intervals to seconds as `f64` for equations. Use a nominal 100 ms step. Treat pause separately. Accelerate local time by executing more steps. Rendering frequency does not determine the physics step size.

Limit steps per frame to prevent accumulating backlog. Reduce achieved acceleration when computation falls behind. Advance simulation time only for intervals actually simulated. Local acceleration has a stricter ceiling than global acceleration.

Limits, factors, accumulator implementation and division of state between `SimulationClock`, `SimulationWorld` and the UI remain open. The example of 32 steps per frame was illustrative.

## ADR-008 · Event-driven global simulation

**Proposal.** Predict motion segments and encounter events in advance, then evaluate state on demand without requiring a global tick. Candidate mechanisms include an event queue, invalidation after course changes, synchronization of local regions and smooth acceleration. Watching accelerated flight is the priority scenario. Details remain open. Do not implement the scheduler in the prototype.

## Questions recorded on December 19

- What travel pace and maneuver costs support gameplay? Voyage, thrust and combat values were hypotheses.
- Who owns the engine command? Should `burn_engine` survive, how should it share logic with ship advancement and how will main and maneuvering engines interact?
- How should object identity, player commands, AI and autopilot work?
- How can predictions and execution agree? No fixed correction factor was selected. Check constant-exhaust-velocity assumptions when engine modes change.

Some questions have since progressed. Consult the latest propulsion records and handoff before resuming work.
