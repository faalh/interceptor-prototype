# Spacecraft captain simulator

Start with the [current handoff](PROJECT_CONTEXT.md) and check the referenced behavior against the latest source and tests. The [learning and implementation roadmap](ROADMAP.md) identifies the next exercise and proposed mechanical work.

## Decision records

| Records | Topics |
| --- | --- |
| [ADR-001–008](ARCHITECTURE_FOUNDATIONS.md) | Gameplay goals, stage boundaries, dimensions, presentation, units, frames and local time. ADR-008 remains a proposal. |
| [ADR-009–012](ARCHITECTURE_DECISIONS.md) | Subsystem contracts, operating states, scalar propulsion and motion integration |

Decision records describe design intent. The handoff distinguishes working code from planned changes. Update the current documents in place and preserve historical snapshots under dated archive directories.

## Working references

- [Project instructions](PROJECT_INSTRUCTIONS.md) cover collaboration, language, teaching and review.
- [Repository instructions](../AGENTS.md) cover implementation and verification.
- [Return delta-v](RETURN_DELTA_V.md) records a future navigation idea in Russian.
- [Rust module guide](RUST_MODULE_STRUCTURE_GUIDE.md) is an early learning reference in Russian.

## History

The [archive](archive/) preserves previous snapshots in their original language, including the [December 19 handoff](archive/2026-12-19/PROJECT_CONTEXT_2026-12-19.md) and [original decision log](archive/2026-12-19/ARCHITECTURE_DECISIONS_2026-12-19.md). CURRENT in a historical filename refers to the snapshot date.
