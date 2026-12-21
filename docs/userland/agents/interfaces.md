# Agent forge interfaces

This page is for someone driving the forge or reading what it leaves. Each
the full use of command, with its flags, is in the person guide
([docs/using/agents.md](../../using/agents.md)).

## Commands

| Command | What it does |
|---|---|
| `forge new <prompt> [<folder>]` | `hall` from the prompt alone, one approval asked at the terminal, then the build laid out in the folder [`src/main.rs:58`](../../../userland/agent_forge/src/main.rs#L58 "new") [`forge/new.rs:19`](../../../userland/agent_forge/src/forge/new.rs#L19 "approves") |
| `forge run <folder>` | The folder built again from the code it holds; tests that changed since they were approved are shown and asked again [`src/main.rs:60`](../../../userland/agent_forge/src/main.rs#L60 "run") [`cli/new.rs:21`](../../../userland/agent_forge/src/cli/new.rs#L21 "approved") |
| `forge spec <prompt> <project>` | the model of the planner writes the specification and its sealed tests, kept only if the tests parse and fail on an empty tree [`src/main.rs:83`](../../../userland/agent_forge/src/main.rs#L83 "spec") [`forge/spec.rs:18`](../../../userland/agent_forge/src/forge/spec.rs#L18 "parses") |
| `forge hall <goal> <project>` | `spec`, then the plan, kept in `<project>/hall/` for approval [`src/main.rs:82`](../../../userland/agent_forge/src/main.rs#L82 "hall") [`forge/hall.rs:17`](../../../userland/agent_forge/src/forge/hall.rs#L17 "hall") |
| `forge check <project> <scratch>` | The sealed tests, run on the code the project starts from [`src/main.rs:71`](../../../userland/agent_forge/src/main.rs#L71 "check") |
| `forge seal <project>` | The seal root: the hash of exactly these tests [`src/main.rs:54`](../../../userland/agent_forge/src/main.rs#L54 "seal") |
| `forge run <project> <run> --approve <root> ...` | A run, after the one approval of the user [`src/main.rs:61`](../../../userland/agent_forge/src/main.rs#L61 "run") [`cli/run.rs:73`](../../../userland/agent_forge/src/cli/run.rs#L73 "approve") |
| `forge replay <run> [--events on]` | The log of the run, checked and folded [`src/main.rs:84`](../../../userland/agent_forge/src/main.rs#L84 "replay") |
| `forge verify <run>` | A shipped run and its receipt, checked from its files [`src/main.rs:80`](../../../userland/agent_forge/src/main.rs#L80 "verify") [`forge/audit.rs:16`](../../../userland/agent_forge/src/forge/audit.rs#L16 "shipped") |
| `forge report <runs>` | The overnight report: every run under a folder, each claim beside the record of its log that says it [`src/main.rs:76`](../../../userland/agent_forge/src/main.rs#L76 "report") [`cli/overnight.rs:18`](../../../userland/agent_forge/src/cli/overnight.rs#L18 "claim") |
| `forge bench <suite> <runs>` | Every project of a benchmark, graded on its own, and the summary [`src/main.rs:64`](../../../userland/agent_forge/src/main.rs#L64 "bench") |
| `forge bench-check <suite> <scratch>` | That a benchmark is fair [`src/main.rs:65`](../../../userland/agent_forge/src/main.rs#L65 "bench_check") [`cli/bench_check.rs:38`](../../../userland/agent_forge/src/cli/bench_check.rs#L38 "fair") |
| `forge examples <runs> <out>`, `forge testers <runs>` | The verified examples, and how often the tests of a tester fail on a change whose sealed tests passed, gathered from runs [`src/main.rs:66`](../../../userland/agent_forge/src/main.rs#L66 "examples") [`src/main.rs:74`](../../../userland/agent_forge/src/main.rs#L74 "testers") |
| `forge apply <project> <run>`, `forge pack <out>` | A shipped change applied to a repository; a LoRA adapter made a skill pack [`src/main.rs:67`](../../../userland/agent_forge/src/main.rs#L67 "apply") [`src/main.rs:81`](../../../userland/agent_forge/src/main.rs#L81 "pack") [`cli/pack.rs:17`](../../../userland/agent_forge/src/cli/pack.rs#L17 "LoRA") |

## A project

A folder with its prompt in `PROMPT` and its sealed tests in
`tests/sealed/`. A benchmark project adds `GRADE`, its tier from 1 to 5. [`bench/suite.rs:48`](../../../userland/agent_forge/src/bench/suite.rs#L48 "GRADE") A folder made by `forge new` also holds
its code, `hall/`, and `.forge/` with each run in `run-N` and the seal
root its user approved in `approved`. [`forge/folder.rs:63`](../../../userland/agent_forge/src/forge/folder.rs#L63 "run") [`forge/folder.rs:88`](../../../userland/agent_forge/src/forge/folder.rs#L88 "approved")

## The engine trait

```rust
pub trait Engine {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError>;
}
```

[`engine/abi.rs:104`](../../../userland/agent_forge/src/engine/abi.rs#L104 "Engine") `engine/tide.rs` serves it from Tide in process, one
deterministic session per question, each answer with its engine receipt. [`engine/tide.rs:18`](../../../userland/agent_forge/src/engine/tide.rs#L18 "deterministic") [`engine/tide.rs:115`](../../../userland/agent_forge/src/engine/tide.rs#L115 "receipt")
The question is the source of copy drafts of its session: an answer that
repeats code the question shows is made in fewer waves and is the same
answer. [`engine/tide.rs:92`](../../../userland/agent_forge/src/engine/tide.rs#L92 "drafts") [`tests/tide_tests.rs:33`](../../../userland/agent_forge_proofs/src/tests/tide_tests.rs#L33 "tide")
`engine/llama.rs` asks the server of llama.cpp on the loopback. [`engine/llama.rs:18`](../../../userland/agent_forge/src/engine/llama.rs#L18 "loopback") The models file
names the model of each role and its engine (`<name> tide <gguf>` for Tide) [`cli/run.rs:37`](../../../userland/agent_forge/src/cli/run.rs#L37 "tide");
`models.lock` in the run pins the SHA-256 of each one. [`cli/pins.rs:103`](../../../userland/agent_forge/src/cli/pins.rs#L103 "models.lock")

## What a run writes

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    run[forge run] -->|NTGE v1 events| ntge[log.ntge]
    run -->|NEVL v1 records| nevl[log.nevl]
    run -->|questions, answers, receipts| talk[talk/]
    run -->|attempt trees| wt[wt/]
    run -->|on ship| package[package/: tree, manifest, RECEIPT_LINKS.json]
    ntge -->|forge replay, forge verify| check[Checked log]
```

| File | Format |
|---|---|
| `graph.txt` | `nonos-taskgraph 1` [`abi/task_graph_file.md:3`](../../../abi/task_graph_file.md#L3 "nonos-taskgraph") |
| `log.ntge` | Task graph events, each linked to the one before [`abi/task_graph_events.md:5`](../../../abi/task_graph_events.md#L5 "NTGE") [`event/chain.rs:33`](../../../userland/agent_graph/src/event/chain.rs#L33 "new") |
| `log.nevl` | NEVL v1, read by the City and the jury [`abi/event_log.md:1`](../../../abi/event_log.md#L1 "NEVL") [`forge/recorder.rs:52`](../../../userland/agent_forge/src/forge/recorder.rs#L52 "log.nevl") |
| `models.lock` | The model of each role, engine and file digests [`cli/pins.rs:49`](../../../userland/agent_forge/src/cli/pins.rs#L49 "role") |
| `package/` | The tree, a manifest naming the graph, seal root, tree, approver and log head by hash, and `RECEIPT_LINKS.json` [`forge/ship.rs:79`](../../../userland/agent_forge/src/forge/ship.rs#L79 "seal_root") [`forge/links.rs:84`](../../../userland/agent_forge/src/forge/links.rs#L84 "RECEIPT_LINKS") [`abi/receipt_chain.md:1`](../../../abi/receipt_chain.md#L1 "NRC") |
