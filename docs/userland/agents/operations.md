# Agent forge operations

This page is for someone building, testing or measuring the forge.

## Build and test

| What | Command |
|---|---|
| The forge | `cargo build --release --locked` in `userland/agent_forge` [`agent_forge/Cargo.toml:11`](../../../userland/agent_forge/Cargo.toml#L11 "name") |
| Its tests | `cargo test --release` in `userland/agent_forge_proofs` [`agent_forge_proofs/Cargo.toml:12`](../../../userland/agent_forge_proofs/Cargo.toml#L12 "name") |
| The tests of the task graph | `cargo test --release` in `userland/agent_graph_proofs` [`agent_graph_proofs/Cargo.toml:10`](../../../userland/agent_graph_proofs/Cargo.toml#L10 "name") |

`agent_forge_proofs` covers the box (escapes, submounts, terminals) [`tests/mod.rs:24`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L24 "box_escape_tests") [`tests/mod.rs:25`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L25 "box_submount_tests") [`tests/mod.rs:27`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L27 "box_tty_tests"),
refused writes [`tests/mod.rs:47`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L47 "file_writes_tests"), the loop guard [`tests/mod.rs:109`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L109 "stuck_tests"), receipts [`tests/mod.rs:22`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L22 "audit_tests") and the NEVL log [`tests/mod.rs:28`](../../../userland/agent_forge_proofs/src/tests/mod.rs#L28 "build_nevl_tests").

## The benchmark

`benchmarks/autonomy` holds 50 projects, `01-roman-numerals` to
`50-pubsub`, each a `PROMPT`, a `GRADE` tier from 1 to 5 and sealed tests. [`01-roman-numerals/GRADE:1`](../../../benchmarks/autonomy/01-roman-numerals/GRADE#L1 "1") [`bench/suite.rs:48`](../../../userland/agent_forge/src/bench/suite.rs#L48 "GRADE")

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
on what shipped, and the forge itself did not fail. [`bench/report.rs:46`](../../../userland/agent_forge/src/bench/report.rs#L46 "autonomous")
The summary gives the autonomy rate overall and by tier, how often the
planner own plan was used, tokens in all and per finished project, and finished
projects per hour of the wall time of the run, the time of every project counted. [`bench/report.rs:80`](../../../userland/agent_forge/src/bench/report.rs#L80 "summary") [`bench/report.rs:106`](../../../userland/agent_forge/src/bench/report.rs#L106 "hourly")

## With no flags

A run that names no models asks the shipped set of its machine class
[`abi/engine.toml:383`](../../../abi/engine.toml#L383 "agents_4g") [`cli/shipped.rs:35`](../../../userland/agent_forge/src/cli/shipped.rs#L35 "AGENTS"): the class is chosen by
the `MemAvailable` of the machine [`cli/memory.rs:24`](../../../userland/agent_forge/src/cli/memory.rs#L24 "available_mib"), or named with
`--class 4g|8g|16g|32g`. [`cli/models.rs:18`](../../../userland/agent_forge/src/cli/models.rs#L18 "class") The files are looked for in `--models-dir`, else
`$NONOS_MODELS`, else `~/.nonos/models` [`cli/models.rs:47`](../../../userland/agent_forge/src/cli/models.rs#L47 "NONOS_MODELS"), by the sizes `MODELS.md` pins,
under any file name [`cli/found.rs:32`](../../../userland/agent_forge/src/cli/found.rs#L32 "find"); one whose SHA-256 is not the pinned
one is refused before a token is asked. [`cli/found.rs:65`](../../../userland/agent_forge/src/cli/found.rs#L65 "pinned") A task gets six attempts [`forge/config.rs:28`](../../../userland/agent_forge/src/forge/config.rs#L28 "ATTEMPTS"), the
engine every core. [`cli/run.rs:61`](../../../userland/agent_forge/src/cli/run.rs#L61 "available_parallelism") On the 16 GB class a coder that repeats a failed
change moves to the 14B coder; on the 32 GB class every role asks the
14B coder, and a coder that repeats a failed change moves to the 32B
coder. [`cli/shipped.rs:39`](../../../userland/agent_forge/src/cli/shipped.rs#L39 "coder-14b") [`cli/shipped.rs:39`](../../../userland/agent_forge/src/cli/shipped.rs#L39 "coder-32b") `--models <file>` names other models and
turns the shipped set off. [`cli/models.rs:19`](../../../userland/agent_forge/src/cli/models.rs#L19 "models")

## Measured so far

From the release gates, row C2: the benchmark is built, and 10
of the 50 projects have been run, on small models. [`release/0.9.4-gates-ai.md:56`](../../release/0.9.4-gates-ai.md#L56 "C2") Its autonomy rate and
finished projects per hour on each machine class are not yet measured;
they come from runs of `forge bench` on an x86-64 host with KVM, one guest per class, with the
models the Tide of each class serves.

## Not yet shown

- C2 on every class, published with its models, commit and machine.
- C3, finished tasks per hour against the best agent stack on the same
  machine.
