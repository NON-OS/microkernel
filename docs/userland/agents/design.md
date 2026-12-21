# Agent forge design

This page is for someone changing the forge. It describes how a run moves
each task from plan to merge, what each role is asked, and what ends a
task. The code is in `userland/agent_forge/src/forge` and
`userland/agent_graph/src`.

## A task life

Every move of a task is an event that `agent_graph` replay applies
before the recorder writes it, so the log of a run always
replays. A move the rules refuse is not an event: a forge fault that would break a rule stops the run instead of being written. [`forge/recorder.rs:17`](../../../userland/agent_forge/src/forge/recorder.rs#L17 "replay") The moves a task may make are fixed in one table. [`src/state.rs:46`](../../../userland/agent_graph/src/state.rs#L46 "may_move")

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

The project is shipped when every task merged, its package the green tree [`forge/run.rs:113`](../../../userland/agent_forge/src/forge/run.rs#L113 "ready") [`replay/project.rs:112`](../../../userland/agent_graph/src/replay/project.rs#L112 "Shipped"), and stopped when any task ended exhausted or blocked. [`replay/project.rs:74`](../../../userland/agent_graph/src/replay/project.rs#L74 "Stopped")

## The roles

| Role | Code | What it is asked | What is kept |
|---|---|---|---|
| Planner | [`agents/planner.rs:49`](../../../userland/agent_forge/src/agents/planner.rs#L49 "planner") | The prompt and the sealed tests: tasks, each with the folders it may write and the sealed tests that judge it | The graph, hashed |
| Coder | [`agents/coder.rs:63`](../../../userland/agent_forge/src/agents/coder.rs#L63 "coder") [`agents/edits.rs:78`](../../../userland/agent_forge/src/agents/edits.rs#L78 "FILE") [`agents/patch.rs:16`](../../../userland/agent_forge/src/agents/patch.rs#L16 "EDIT") | Its task, the green tree, and what failed last time: edits to its folders | The diff, written only inside the box |
| Tester | [`agents/tester.rs:30`](../../../userland/agent_forge/src/agents/tester.rs#L30 "tester") | The task and its diff: tests of its own | Tests that run beside the sealed ones |
| Reviewer | [`agents/reviewer.rs:63`](../../../userland/agent_forge/src/agents/reviewer.rs#L63 "reviewer") [`agents/verdict.rs:28`](../../../userland/agent_forge/src/agents/verdict.rs#L28 "VERDICT") | The diff: approve, or reject with a reason | The verdict |

## Parts

- [What stops a task, and what a failed attempt is told](design-failures.md)
- [An edit of a file that was put back, the tester, and engines](design-edits.md)

## Why

- **Sealed tests first.** An agent that can edit the tests can pass them
  without doing the work; sealing them and boxing every write removes
  that path. [`rules/write.rs:50`](../../../userland/agent_graph/src/rules/write.rs#L50 "write_allowed")
- **Every move replayed before it is written.** A log that replays is one
  a jury can check without trusting the run. [`replay/project.rs:124`](../../../userland/agent_graph/src/replay/project.rs#L124 "replay")
- **Deterministic sessions on Tide.** The answer of a question is fixed by the
  model, the prompt and the seed [`engine/tide.rs:18`](../../../userland/agent_forge/src/engine/tide.rs#L18 "deterministic") [`engine/tide.rs:85`](../../../userland/agent_forge/src/engine/tide.rs#L85 "seed"), so a receipt names it and a second
  machine re-runs it ([docs/userland/tide/records.md](../tide/records.md)).
