# Agent instructions for interceptor-prototype

This Rust prototype explores how a captain controls a spacecraft through commands.

## Scope and decisions

Implement the owner's approved design. For questions, reviews and learning exercises, leave files unchanged unless asked to edit them.

- Read the task, inspect the relevant code and tests, and use [docs/README.md](docs/README.md) to find the applicable architecture decision records (ADRs).
- Use current source and test results to establish actual behavior. Accepted ADRs describe design intent. Dated snapshots, proposals and future work do not authorize implementation.
- Choose local names and equivalent Rust syntax. Carry out specified algorithms, data structures and mechanical refactors. Keep the diff focused.
- Ask before making an unspecified choice about algorithms, types, public APIs, module boundaries, dependencies, physical behavior or game rules.
- Report unrelated defects separately. Leave them untouched.

Preserve unfinished work. Unused methods, imports and variables may belong to a work in progress. Never delete or complete them just to silence diagnostics. During a requested migration, make only the adaptations needed to keep them compatible.

## Rust and simplicity

Follow existing conventions. Prefer concrete types, descriptive names and straightforward control flow. Limited duplication is acceptable. Avoid speculative features, configuration and abstractions. New traits, generic frameworks, custom macros and unsafe code require approval. Support optimization proposals with measurements.

Use ownership and borrowing deliberately. Avoid needless lifetime annotations and cloning just to satisfy the borrow checker. Use `Result` for recoverable errors and `Option` for meaningful absence. Reserve `unwrap()` and `expect()` for tests or explicitly justified invariants. Do not suppress warnings.

## Physics

The owner defines and documents the physical model. Implement only the approved specification. Preserve these conventions unless explicitly directed otherwise.

- Use SI units and `f64` in physical equations. Use seconds for time in equations, radians for angles and radians per second for angular velocity.
- Preserve equations, integration methods, evaluation order, time steps and resource consumption. Do not invent tolerances, rounding, correction factors, limits or gameplay shortcuts.
- Keep planned migrations separate from the current task. An accepted decision alone does not authorize changing existing representations.

## Tests

Implement the specified scenarios. Preserve regression tests and their intent when adapting them. One or two meaningful, deterministic tests per mechanic usually suffice.

You may add one or two further tests when the approved specification uniquely determines the expected result. If unsure, propose the scenario and explain the open question. Never define new behavior through a test.

Do not remove tests, weaken assertions, change expected values just to pass, or invent floating-point tolerances. Avoid coverage targets, exhaustive boundary cases and trivial getter tests without a concrete reason.

## Comments and documentation

Write new code comments, Rustdoc, technical documentation (including review drafts, ADRs, specifications, context snapshots and agent tasks), commits and PRs in English. Preserve the language of existing prose when making a small correction. Follow the owner's requested language for conversation.

Document shared conventions once. Explain exceptions and ambiguities locally. Mention units only for deviations or ambiguous representations. Prefer clear identifiers where practical.

- Use brief inline comments for non-obvious intent, invariants, workarounds or numerical subtleties. Omit comments that merely repeat code, explain basic syntax or speculate about the author's reasoning.
- Add concise Rustdoc for useful, non-trivial public contracts. Cover preconditions, errors, side effects or limitations when they matter. Skip boilerplate.
- Update directly affected technical references and examples within scope. Change README files, ADRs, physical specifications, design documents or this file only on explicit request. Do not create unsolicited reports or change logs.

## Git workflow

For implementation tasks, proceed through an open PR unless the owner specifies a narrower endpoint.

1. Inspect the working tree and fetch the latest `origin/master`. Record the base SHA. Preserve existing local work.
2. Create a dedicated branch with a descriptive prefix such as `feature/`, `fix/`, `refactor/`, `test/`, `docs/` or `chore/`.
3. Run baseline checks, implement the task and validate the result.
4. Review the full diff against the task. Stage only intended changes and check the staged diff with `git diff --cached --check`.
5. Use Conventional Commits. Push the working branch to origin and open a PR targeting `master`. Stop there.

Never commit or push directly to master, merge a PR, force push, rewrite published history or discard someone else's work. Branch deletion requires explicit permission.

## Validation

Before Rust changes, record baseline failures and warnings.

```sh
cargo test --locked
cargo clippy --all-targets --locked
```

After Rust changes, run the following in order.

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo build --locked
cargo test --locked
cargo clippy --all-targets --locked
git diff --check
```

Workspace-wide rustfmt changes are authorized, including outside directly edited files. Protect unrelated local edits before formatting. Do not run automatic Clippy fixes without approval.

All tests must pass. Existing warnings may remain. New warnings require approval. Distinguish regressions from baseline issues. For documentation-only changes, skip Cargo, check affected references and run `git diff --check`.

## External changes

Obtain explicit approval before persistent changes outside the repository, including software installation, global tool settings, persistent environment variables, shell profiles, services, registry entries and permissions. Ask before changing or deleting unrelated files. Ordinary build artifacts and routine tool-managed caches are exempt. Report the authorized branch push and PR in the Git result.

For each command that changes files or settings outside the repository, including temporary changes and failed attempts with possible side effects, record the following.

- Exact command with secrets redacted, purpose and affected paths or settings.
- Prior state, temporary or persistent effect, cleanup status and applicable rollback steps.

Never disclose credentials. Restore only changes attributable to your task.

## Decisions and reporting

Pause the affected work if requirements conflict, an engineering decision is missing, existing behavior cannot be preserved as required, local edits conflict, or a destructive action is needed. Continue independent work where possible.

Describe the problem, consequences, options, recommendation and affected scope. Give a numerical example for physics issues when useful. Wait for the owner's decision. If required checks fail or cannot run, investigate within scope and withhold publication until the checks pass or the owner explicitly accepts the exception.

Keep the final report short. Include the outcome, checks actually run, test counts, existing and new warnings, skipped checks, unresolved issues, branch, base and final SHAs, and PR link as applicable. Include the external command log or state `External changes: None`. Omit routine command transcripts and full diffs unless requested.
