# Agent forge interfaces

This page is for someone driving the forge or reading what it leaves. Each
the full use of command, with its flags, is in the person guide
([docs/using/agents.md](../../using/agents.md)).

## Commands

| Command | What it does |
|---|---|
| `forge new <prompt> [<folder>]` | `hall` from the prompt alone, one approval asked at the terminal, then the build laid out in the folder (`cli/new.rs`, `forge/new.rs`) |
| `forge run <folder>` | The folder built again from the code it holds; a seal root that is not the approved one is asked again (`forge/build.rs`) |
| `forge spec <prompt> <project>` | the model of the planner writes `PROMPT` and `tests/sealed/`, kept only if the tests parse and fail with no code |
| `forge hall <goal> <project>` | `spec`, then the plan, kept in `<project>/hall/` for approval |
| `forge check <project> <scratch>` | The sealed tests, run on the code the project starts from |
| `forge seal <project>` | The seal root: the hash of exactly these tests |
| `forge run <project> <run> --approve <root> ...` | A run, after the one approval of the user |
| `forge replay <run> [--events on]` | The log of the run, checked and folded |
| `forge verify <run>` | A shipped run and its receipt, checked from its files |
| `forge report <runs>` | The overnight report: every run under a folder, each claim beside the record of its log that says it |
| `forge bench <suite> <runs>` | Every project of a benchmark, graded on its own, and the summary |
| `forge bench-check <suite> <scratch>` | the sealed tests of each benchmark project fail on its starting code |
| `forge examples <runs> <out>`, `forge testers <runs>` | The verified examples and the testers' tests, gathered from runs |
| `forge apply <project> <run>`, `forge pack <out>` | A shipped change applied to a repository; a pack of runs |

## A project

A folder with its prompt in `PROMPT` and its sealed tests in
`tests/sealed/`. A benchmark project adds `GRADE`, its tier from 1 to 5
(`bench/suite.rs`). A folder made by `forge new` also holds
its code, `hall/`, and `.forge/` with each run in `run-N` and the seal
root its user approved in `approved` (`forge/folder.rs`).

## The engine trait

```rust
pub trait Engine {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError>;
}
```

`engine/abi.rs`. `engine/tide.rs` serves it from Tide in process, one
deterministic session per question, each answer with its engine receipt.
The question is the source of copy drafts of its session: an answer that
repeats code the question shows is made in fewer waves and is the same
answer (`userland/agent_forge/src/engine/tide.rs`,
`userland/agent_forge_proofs/src/tests/tide_tests.rs`);
`engine/llama.rs` from the server of llama.cpp on the loopback. The models file
names the model of each role and its engine (`<name> tide <gguf>` for Tide);
`models.lock` in the run pins the SHA-256 of each one.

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
| `graph.txt` | `nonos-taskgraph 1` (`abi/task_graph.md`, section 2) |
| `log.ntge` | Task graph events, each linked to the one before (section 5) |
| `log.nevl` | NEVL v1 (`abi/event_log.md`), read by the City and the jury |
| `models.lock` | The model of each role, engine and file digests |
| `package/` | The tree, a manifest naming the graph, seal root, tree and logs by hash, and `RECEIPT_LINKS.json` (`abi/receipt_chain.md`) |
