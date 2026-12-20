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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

## Parts

- [What stops a task, and what a failed attempt is told](design-failures.md)
- [An edit of a file that was put back, the tester, and engines](design-edits.md)

## Why

- **Sealed tests first.** An agent that can edit the tests can pass them
  without doing the work; sealing them and boxing every write removes
  that path.
- **Every move replayed before it is written.** A log that replays is one
  a jury can check without trusting the run.
- **Deterministic sessions on Tide.** The answer of a question is fixed by the
  model, the prompt and the seed, so a receipt names it and a second
  machine re-runs it ([docs/userland/tide/records.md](../tide/records.md)).
