# Agent forge overview

This page is for a reader who needs to know what the agent forge is before
reading its design. The forge turns a written goal and a set of approved
acceptance tests into a finished project, with planner, coder, tester and
reviewer agents asking local models through Tide, and no network.

## The rule it rests on

Tests are the specification. [`abi/task_graph.md:11`](../../../abi/task_graph.md#L11 "rule") A project
acceptance tests are written before any code, hashed into one seal root,
and approved once by the user. [`src/hash.rs:60`](../../../userland/agent_graph/src/hash.rs#L60 "seal_root") [`cli/run.rs:73`](../../../userland/agent_forge/src/cli/run.rs#L73 "approve") From then on no coding agent can change
them: each task runs in a box whose writable folders the graph names, no
write may touch a sealed path, and the graph is refused if one of those
folders holds a sealed test. [`rules/write.rs:50`](../../../userland/agent_graph/src/rules/write.rs#L50 "write_allowed") [`rules/write.rs:56`](../../../userland/agent_graph/src/rules/write.rs#L56 "folder_clear") [`text/cover.rs:31`](../../../userland/agent_graph/src/text/cover.rs#L31 "folder_clear") A change
merges only when every sealed test it must prove passes, no sealed test
that passed before fails after it, and a reviewer approved its diff. [`rules/merge.rs:23`](../../../userland/agent_graph/src/rules/merge.rs#L23 "bound_green") [`rules/merge.rs:38`](../../../userland/agent_graph/src/rules/merge.rs#L38 "may_merge")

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
| `userland/agent_forge` | The `forge` program: runs, roles, the box, engines, benchmark, receipts [`src/lib.rs:27`](../../../userland/agent_forge/src/lib.rs#L27 "engine") |
| `userland/agent_graph` | The task graph: its file, hashes, states, the rules a move must pass, and the replay of a run events [`src/lib.rs:21`](../../../userland/agent_graph/src/lib.rs#L21 "replay") |
| `userland/agent_tokens` | Text to tokens and back for the vocabulary of a model [`src/lib.rs:33`](../../../userland/agent_tokens/src/lib.rs#L33 "Vocab") |
| `userland/agent_forge_proofs`, `userland/agent_graph_proofs` | Their tests |

## What a run produces

A run folder holds `graph.txt` (the graph), `log.ntge` (the task graph
events) and `log.nevl` (the same run in NEVL v1, for the City, the flight
recorder and the jury) [`forge/recorder.rs:52`](../../../userland/agent_forge/src/forge/recorder.rs#L52 "log.ntge") [`forge/left.rs:100`](../../../userland/agent_forge/src/forge/left.rs#L100 "graph.txt"), every exchange with a model in `talk/` [`forge/talk.rs:38`](../../../userland/agent_forge/src/forge/talk.rs#L38 "talk"), each
the worktree of the attempt in `wt/` [`forge/attempt.rs:55`](../../../userland/agent_forge/src/forge/attempt.rs#L55 "wt"), the verified examples in `examples/` [`forge/ship.rs:57`](../../../userland/agent_forge/src/forge/ship.rs#L57 "examples"), and,
when the project ships, `package/` with its receipt. [`forge/ship.rs:74`](../../../userland/agent_forge/src/forge/ship.rs#L74 "package") [`forge/audit.rs:86`](../../../userland/agent_forge/src/forge/audit.rs#L86 "RECEIPT")

## Not yet shown

- The forge on a booted NØNOS image with the box of the kernel itself
  (`linux --box`); runs so far use the host namespaces. [`jail/mod.rs:17`](../../../userland/agent_forge/src/jail/mod.rs#L17 "box")
- The 50-prompt benchmark on every machine class (row C2): built, with 10
  of 50 run on small models. [`release/0.9.4-gates-ai.md:56`](../../release/0.9.4-gates-ai.md#L56 "C2")
