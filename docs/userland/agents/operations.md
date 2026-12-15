# Agent forge operations

This page is for someone building, testing or measuring the forge.

## Build and test

| What | Command |
|---|---|
| The forge | `cargo build --release --locked` in `userland/agent_forge` |
| Its tests | `cargo test --release` in `userland/agent_forge_proofs` |
| The tests of the task graph | `cargo test --release` in `userland/agent_graph_proofs` |

`agent_forge_proofs` covers the box (escapes, submounts, terminals),
refused writes, the loop guard, resume after a crash, receipts and their
signatures, spending limits, the summary of the benchmark and the NEVL log.

## The benchmark

`benchmarks/autonomy` holds 50 projects, `01-roman-numerals` to
`50-pubsub`, each a `PROMPT`, a `GRADE` tier from 1 to 5 and sealed tests.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    suite[benchmarks/autonomy] -->|each project| one[forge run, no help]
    one -->|shipped, sealed tests passed| grade[Entry]
    grade -->|all projects| summary[summary: autonomy rate, tiers, tokens, per hour]
```

```
forge bench-check benchmarks/autonomy <scratch>
forge bench benchmarks/autonomy <runs> --approver <key> --models <file> --server <llama-server>
```

A project counts as autonomous when it shipped, every sealed test passes
on what shipped, and the forge itself did not fail (`bench/report.rs`).
The summary gives the autonomy rate overall and by tier, the planner
the use of own plan, tokens in all and per finished project, and finished
projects per hour of the wall time of the run, the time of every project counted.

## With no flags

A run that names no models asks the shipped set of its machine class
(`abi/engine.toml` `[agents_*]`, `cli/shipped.rs`): the class is chosen by
the `MemAvailable` of the machine (`cli/memory.rs`), or named with
`--class 4g|8g|16g|32g`. The files are looked for in `--models-dir`, else
`$NONOS_MODELS`, else `~/.nonos/models`, by the sizes `MODELS.md` pins
(`cli/found.rs`), under any file name; one whose SHA-256 is not the pinned
one is refused before a token is asked. A task gets six attempts, the
engine every core. On the 16 GB class a coder that repeats a failed
change moves to the 14B coder; on the 32 GB class every role asks the
14B coder, and a coder that repeats a failed change moves to the 32B
coder, held whole. `--models <file>` names other models and
turns the shipped set off.

## Measured so far

From `docs/release/0.9.4-gates.md`, row C2: the benchmark is built, and 10
of the 50 projects have been run, on small models. Its autonomy rate and
finished projects per hour on each machine class are not yet measured;
they come from runs of `forge bench` on an x86-64 host with KVM, one guest per class, with the
models the Tide of each class serves.

## Not yet shown

- C2 on every class, published with its models, commit and machine.
- C3, finished tasks per hour against the best agent stack on the same
  machine.
