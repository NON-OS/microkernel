# Agent forge design

This page is for someone changing the forge. It describes how a run moves
each task from plan to merge, what each role is asked, and what ends a
task. The code is in `userland/agent_forge/src/forge` and
`userland/agent_graph/src`.

## A task life

Every move of a task is an event that `agent_graph` replay applies
before the recorder writes it (`forge/recorder.rs`), so the log of a run always
replays. A move the rules refuse is not an event.

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> ready: every dependency merged
    pending --> blocked: a dependency exhausted or blocked
    ready --> building: a coder takes attempt n
    building --> testing: files written inside the box
    building --> rewound: a write outside its folders
    testing --> reviewing: sealed and testers' tests green
    testing --> rewound: a test red
    reviewing --> merged: the reviewer approves the diff
    reviewing --> rewound: the reviewer rejects it
    rewound --> ready
    building --> exhausted: an allowance spent
    testing --> exhausted
    reviewing --> exhausted
    rewound --> exhausted: the loop guard
    merged --> [*]
```

The project is shipped when every task merged and every sealed test passes
on the final tree, and stopped when any task ended exhausted or blocked.

## The roles

| Role | Code | What it is asked | What is kept |
|---|---|---|---|
| Planner | `agents/planner.rs` | The prompt and the sealed tests: tasks, each with the folders it may write and the sealed tests that judge it | The graph, hashed |
| Coder | `agents/coder.rs`, `edits.rs`, `patch.rs` | Its task, the green tree, and what failed last time: edits to its folders | The diff, written only inside the box |
| Tester | `agents/tester.rs` | The task and its diff: tests of its own | Tests that run beside the sealed ones |
| Reviewer | `agents/reviewer.rs`, `verdict.rs` | The diff: approve, or reject with a reason | The verdict |

## What stops a task

- **Allowances** (`forge/limits.rs`, `allowances.rs`): attempts, tokens,
  wall time and spend each end a task when spent.
- **The loop guard** (`agent_graph` `rules/guard.rs`): an attempt whose
  diff hash equals an earlier failed attempt from the same base tree is
  a repeat; a second repeat ends the task exhausted.
- **The box** (`jail/`): new user, mount, network and pid namespaces, a
  root of the program folders of the system read-only, and the worktree at
  `/tmp/wt` read-only but for the folders of the task. A refused write is a
  `refused` event.
- **The test runners** (`check/`): a shell or JavaScript test file runs
  as it is. A C, Rust or Python file is built in the box first (`cc
  -std=c11`, `rustc --test` from the first toolchain the run names,
  Python `compile`) and then run. A file that does not build fails, and
  so does a Rust file with no test in it. Each build is a `build_done`
  record in `log.nevl`.

## Engines

Roles ask through one trait, `engine::Engine::ask` (`engine/abi.rs`).
Behind it, Tide in process: each question is a deterministic session
whose receipt digest the run keeps in `talk/`, its text turned into
tokens by `agent_tokens`. Or the server of llama.cpp on the loopback. A models
line `<name> tide <gguf>` puts a model on Tide.

## Why

- **Sealed tests first.** An agent that can edit the tests can pass them
  without doing the work; sealing them and boxing every write removes
  that path.
- **Every move replayed before it is written.** A log that replays is one
  a jury can check without trusting the run.
- **Deterministic sessions on Tide.** the answer of a question is fixed by the
  model, the prompt and the seed, so a receipt names it and a second
  machine re-runs it ([docs/userland/tide/records.md](../tide/records.md)).
