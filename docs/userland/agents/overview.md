# Agent forge overview

This page is for a reader who needs to know what the agent forge is before
reading its design. The forge turns a written goal and a set of approved
acceptance tests into a finished project, with planner, coder, tester and
reviewer agents asking local models through Tide, and no network.

## The rule it rests on

Tests are the specification (`abi/task_graph.md`, section 1). A project
acceptance tests are written before any code, hashed into the task graph,
and approved once by the user. From then on no coding agent can change
them: each task runs in a box whose writable folders the graph names, and
the graph is refused if one of those folders holds a sealed test. A change
merges only when every sealed test it must prove passes, no sealed test
that passed before fails after it, and a reviewer approved its diff.

## Where it sits

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    user[User] -->|approves the seal root| forge[forge run]
    forge -->|tasks, events| agraph[agent_graph]
    forge -->|questions| engine[Engine trait]
    engine -->|deterministic sessions| tide[Tide, in process]
    engine -->|HTTP on loopback| llama[llama.cpp server]
    forge -->|task programs| jail[Box: namespaces, worktree]
    forge -->|log.ntge, log.nevl| logs[Run folder]
    logs -->|engine and task records| city[City, flight recorder, jury]
```

| Crate | What it holds |
|---|---|
| `userland/agent_forge` | The `forge` program: runs, roles, the box, engines, benchmark, receipts |
| `userland/agent_graph` | The task graph: its file, hashes, states, the rules a move must pass, and the replay of a run events |
| `userland/agent_tokens` | Text to tokens and back for the vocabulary of a model, for the sessions of Tide |
| `userland/agent_forge_proofs`, `userland/agent_graph_proofs` | Their tests |

## What a run produces

A run folder holds `graph.txt` (the graph), `log.ntge` (the task graph
events) and `log.nevl` (the same run in NEVL v1, for the City, the flight
recorder and the jury), every exchange with a model in `talk/`, each
the worktree of the attempt in `wt/`, the verified examples in `examples/`, and,
when the project ships, `package/` with its receipt.

## Not yet shown

- The forge on a booted NØNOS image with the box of the kernel itself
  (`linux --box`); runs so far use the host namespaces (`jail/`).
- The 50-prompt benchmark on every machine class (row C2): built, with 10
  of 50 run on small models (`docs/release/0.9.4-gates.md`).
