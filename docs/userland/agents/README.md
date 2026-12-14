# Agents

The agent forge turns a written goal and a set of acceptance tests into a finished project, offline,
with planner, coder, tester and reviewer agents asking local models through
[Tide](../tide/README.md). Its one rule is that the tests are the specification: they are written
before any code, approved once by the person, and sealed, and no agent can change them afterwards.
A change merges only when every sealed test it must prove passes, nothing that passed before
fails, and a reviewer approved its diff.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    goal["goal, in words"]:::ring3 -->|"forge new"| plan["planner<br/>spec, tests, task graph"]:::ring3
    plan -->|"approved once"| seal["sealed tests<br/>hashed into the graph"]:::trusted
    seal -->|"forge run"| code["coder<br/>in a box, its worktree alone"]:::ring3
    code -->|"a write inside a sealed test"| deny["refused"]:::refused
    code -->|"diff"| test["tester<br/>runs the sealed tests"]:::ring3
    test -->|"green"| rev["reviewer<br/>approves the diff"]:::ring3
    rev -->|"merge"| ship["package and receipt"]:::trusted
    code -->|"events"| rec["flight recorder<br/>log.ntge, log.nevl"]:::trusted
    rec -->|"replay"| city["the City"]:::ring3
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## The rule, in code

A task writes only where its box allows, and never inside a sealed test
([`userland/agent_graph/src/rules/write.rs:48-52`](../../../userland/agent_graph/src/rules/write.rs#L50 "write_allowed")):

```rust
/// Whether a write to `path` goes ahead: the box allows it and it touches
/// no sealed test.
pub fn write_allowed(box_allows: bool, path: &[u8], sealed: &[Vec<u8>]) -> bool {
    box_allows && !under_any(path, sealed)
}
```

The graph reader refuses a task given a folder that is, holds or lies inside a sealed test, so
the refusal comes before any code is written ([design](design.md)).

## What a run produces

A run folder holds the graph, the task graph events (`log.ntge`) and the same run in NEVL v1
(`log.nevl`) for the City, the flight recorder and a jury; every exchange with a model; the
worktree of each attempt; and, when the project ships, its package with a receipt
([overview](overview.md)). A run resumes from its log, and a broken task recovers from what its
failure said.

## Status of the 0.9.4 rows

From [the AI rows](../../release/0.9.4/ai.md) and [the gates](../../release/0.9.4-gates-ai.md):

| Row | What | Status |
|---|---|---|
| C-1 | the planner writes spec and tests; the person approves once; the tests are sealed | built |
| C-2 | one box per agent with its worktree alone | built |
| C-3 | diffs, review and merge only on green | built |
| C-4 | recovery from the flight recorder | built |
| C-8 | persistent agents across reboots, the forge side | built |
| C-10 | the morning report, every claim with a receipt | built |
| C2 | the 50-prompt benchmark per machine class | built, 10 of 50 run on small models |
| C-5 | a run recorded on a booted image | open |
| C-6, C-7, C-9 | the benchmark published per class, five times the tasks per hour of the best agent stack, the autonomy rate rising week over week | open |

## The pages

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | What the forge is, which crates make it, and what a run produces |
| [design.md](design.md) | How a run moves a task from plan to merge, and what stops it |
| [interfaces.md](interfaces.md) | The `forge` commands, the files of a project, the engine trait and the logs |
| [operations.md](operations.md) | How to build, run, replay and benchmark it, and what is measured so far |

The guide for a person is [docs/using/agents.md](../../using/agents.md). The bytes of the task
graph are [abi/task_graph.md](../../../abi/task_graph.md). What 0.9.4 adds is in
[What is new: agents](../../release/0.9.4-what-is-new/agents.md).

## Limits

- Runs so far use the host namespaces as the box (`jail/`); the forge on a booted NØNOS image,
  in the box of the kernel itself, is row C-5, open.
- The autonomy rate and finished projects per hour are not yet measured on any machine class.
