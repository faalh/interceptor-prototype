# Architecture decisions · Propulsion and subsystem contracts

December 22, 2026 · Design review · [Implementation snapshot](PROJECT_CONTEXT.md) · [Roadmap](ROADMAP.md)

These records capture the design agreed in discussion for review. The type names illustrate responsibilities. Exact Rust signatures remain open. ADR-001–007 retain their existing scope and ADR-008 remains a proposal.

## ADR-009 · Stable subsystem contracts

**Decision.** Define what consumers need before designing a subsystem's internal representation. A public contract specifies units, time references, observable behavior, side effects, errors and boundary conditions as well as signatures.

Each subsystem owns its invariants. Consumers should be able to keep using its contract as the physical model or numerical algorithm evolves. Revise the contract when a concrete requirement justifies the cost. Anticipating a future requirement does not commit us to implementing it now.

Start with responsibilities and consumers, then specify the interface and edge cases. Choose the internal representation last. Verify behavior through the public interface wherever practical. Ordinary Rust methods suffice until a concrete need for polymorphism arises.

**Consequence.** Changes to the engine model should stay local. For example, callers must know whether a reported thrust is instantaneous or averaged, even when both use the same Rust type.

## ADR-010 · Operating modes and subsystem steps

**Decision.** Use a finite state machine where distinct modes and transitions clarify behavior. A passive resource container such as a tank needs no state machine merely because it belongs to a spacecraft. Each active subsystem may have its own step signature.

The engine owns its operating state. A control request changes the requested mode. Actual operation may eventually lag or be limited. The prototype can respond immediately. The distinction must remain observable without prescribing duplicate storage.

| Event | Result |
| --- | --- |
| Creation | Off, initial |
| Accepted start or throttle adjustment with supply available | Running at the selected setting in the initial model |
| Commanded shutdown while running | Off, commanded |
| Last available propellant consumed | Off, supply depleted. Account for all thrust delivered before shutdown. |
| Step while remaining off | Zero impulse, zero temporal moment, no consumption. Preserve the shutdown reason. |

An expected operational event such as depletion is a successful simulation outcome. Invalid inputs, numerical overflow and broken invariants require separate error handling. Startup delays, damage and thermal limits are future cases.

**Consequence.** The ship coordinates systems without having to implement engine-specific transitions. A status query can explain an automatic shutdown. Restart policy remains open.

## ADR-011 · Scalar propulsion and spacecraft motion

**Decision.** The ship accepts a direction and throttle through `ThrustCommand`. It selects the supply tank, requests an engine mode through `EngineControl` and applies the resulting scalar output along a unit vector. The engine does not need world coordinates, mounting geometry, ship mass or velocity to advance its own operation.

The prototype redirects thrust instantly. This is a gameplay simplification. Later, hull orientation and mount orientation can determine the force direction. The mount's offset from the center of mass also affects torque. Navigation, feedback control, allocation across thrusters and maneuver sequences remain future work.

| Consumer | Contract |
| --- | --- |
| Ship controller | Request off or a validated throttle setting. Off is a regular operating mode. |
| Simulation | Advance the engine for an interval using the supply selected by the ship. Obtain the interval contribution defined in ADR-012. |
| Instruments and controllers | Query one telemetry snapshot with status, shutdown reason when off, requested mode, actual throttle, current thrust in N and mass flow in kg/s. |
| Planning tools | Distinguish rated capability from instantaneous measurements, including while switched off. |

**Consequence.** A telemetry snapshot at the end of a step may show zero thrust even when the engine delivered a nonzero impulse. The interval contribution must remain available to the integrator. Its delivery mechanism is open.

## ADR-012 · Impulse and first temporal moment of thrust

**Decision.** For an interval of duration $T$ in seconds, measure $t$ in seconds from its beginning. Given scalar thrust $F(t)$ in newtons, the engine supplies impulse $J$ in N·s and the first temporal moment of thrust $M$ in N·s². This moment describes timing and is distinct from torque.

$$
J = \int_0^T F(t)\,dt, \qquad M = \int_0^T t F(t)\,dt
$$

Use the ship's mass $m$ in kg before withdrawal and a fixed thrust unit vector $\vec d$ over the substep. Given initial velocity $\vec v_0$ in m/s and position $\vec x_0$ in m, the ship computes

$$
\vec v_1 = \vec v_0 + \vec d\frac{J}{m}, \qquad
\vec x_1 = \vec x_0 + \vec v_0 T + \vec d\frac{TJ-M}{m}.
$$

An impulse delivered early changes position for longer than the same impulse delivered late. Instantaneous thrust loses past activity. Average thrust or impulse alone preserves the velocity change but loses that timing. A force and burn duration suffice only for a restricted profile with known timing.

For constant thrust $F$ from the start until time $b$ with $0 \le b \le T$, use $J=Fb$ and $M=Fb^2/2$. Both are zero when off. When summing segments, use a common time origin. For a segment starting at offset $a$, add $M_{local}+aJ_{local}$ to the interval moment.

### Worked check

A ship initially at rest has a starting mass of 10,000 kg. During a 100 ms step, 10,000 N of thrust consumes the available 1.5 kg at 20 kg/s. The engine runs for 0.075 s, then the ship coasts for the remaining 0.025 s with zero thrust.

| Quantity | Expected value |
| --- | ---: |
| Impulse | 750 N·s |
| First temporal moment | 28.125 N·s² |
| Speed gained | 0.075 m/s |
| Displacement along thrust | 0.0046875 m |
| Remaining propellant | 0 kg |
| Final engine status | Off due to depletion |

**Limits.** With exact moments the equations are exact under the fixed mass and direction assumptions. Freeze mass for a single integration substep only, then account for consumed propellant. Use SI units and `f64` in equations. ADR-007 defines a nominal 100 ms local step. Rotating thrust directions and continuously changing mass require revisiting the approximation.
