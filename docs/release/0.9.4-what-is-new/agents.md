# Agents, the thought and the bot

The agents build a project from tests the user approves once: a planner writes the specification and sealed tests, coders work in boxes, and a change merges only when its sealed tests pass and a reviewer approves. 0.9.4 adds the `forge` program (`userland/agent_forge`), the task graph it is held to (`userland/agent_graph`), a flight recorder every run can be resumed from, the thought (a copy-free fork of working memory and a grant filter in the kernel), and the rows of the bot and of self-improvement, which have no code yet. The engine the agents ask is on [tide.md](tide.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    user[user approves the seal root]:::trusted
    plan[planner: spec, sealed tests, plan]:::ring3
    tg[agent_graph: task graph and rules]:::ring3
    box[jail box: worktree alone]:::ring3
    coder[coder, tester, reviewer]:::ring3
    tide[Tide session per question]:::ring3
    write[write outside the box]:::refused
    rec[flight recorder: NTGE and NEVL]:::trusted
    guard[loop guard and rewind]:::ring3
    merge[merge on green and approval]:::ring3
    resume[forge run: resume from the log]:::ring3
    thought[src/thought: fork and grants]:::ring0
    user -->|seal root| plan
    plan -->|tasks and limits| tg
    tg -->|box policy| box
    box -->|files written| coder
    coder -->|questions| tide
    box -->|refused path| write
    coder -->|events| rec
    rec -->|replayed fold| guard
    guard -->|failure told| coder
    coder -->|green change| merge
    rec -->|log that replays| resume
    tide -->|pages forked, none copied| thought
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### The forge

- `forge new "<prompt>" [<folder>]` asks the planner for the specification, sealed tests and plan, shows them once, and on yes builds into an ordinary folder; `forge run <folder>` builds it again. [`userland/agent_forge/src/main.rs:58`](../../../userland/agent_forge/src/main.rs#L58 "new"), [`userland/agent_forge/src/forge/new.rs:35`](../../../userland/agent_forge/src/forge/new.rs#L35 "new_project")
- The language of the suite (Python, shell, JavaScript) is read from the prompt, and a suite is taken only if it parses and fails with no code. [`userland/agent_forge/src/agents/lang.rs:23`](../../../userland/agent_forge/src/agents/lang.rs#L23 "Lang"), [`userland/agent_forge/src/forge/spec_judge.rs:32`](../../../userland/agent_forge/src/forge/spec_judge.rs#L32 "judge")
- Each task runs in a box of new user, mount, network and pid namespaces holding only its worktree; a box holds at most 4096 tasks, as root too. [`userland/agent_forge/src/jail/host.rs:70`](../../../userland/agent_forge/src/jail/host.rs#L70 "run"), [`userland/agent_forge/src/jail/cap.rs:33`](../../../userland/agent_forge/src/jail/cap.rs#L33 "MAX_TASKS")
- A change merges only when its bound sealed tests pass and the reviewer approves; a tester failing test is evidence, never a veto. [`userland/agent_forge/src/forge/attempt.rs:109`](../../../userland/agent_forge/src/forge/attempt.rs#L109 "may_merge"), [`userland/agent_forge/src/forge/extra.rs:67`](../../../userland/agent_forge/src/forge/extra.rs#L67 "extra")
- Coders write whole files or EDIT hunks, unified diffs included; a hunk found at another indent is moved back as a block. [`userland/agent_forge/src/agents/unified.rs:29`](../../../userland/agent_forge/src/agents/unified.rs#L29 "unified"), [`userland/agent_forge/src/agents/shift.rs:29`](../../../userland/agent_forge/src/agents/shift.rs#L29 "place")
- Each role model is pinned by the SHA-256 of its file in `models.lock`; a resumed run on other files is refused. [`userland/agent_forge/src/cli/pins.rs:102`](../../../userland/agent_forge/src/cli/pins.rs#L102 "check_pins")
- On Tide each question is a deterministic session whose receipt digest the run keeps in `talk/`, the question handed in as its copy source; `forge passes` and `forge bench` report waves, drafted tokens kept and memo answers. [`userland/agent_forge/src/engine/tide.rs:38`](../../../userland/agent_forge/src/engine/tide.rs#L38 "Tide"), [`userland/agent_forge/src/engine/tide_spent.rs:27`](../../../userland/agent_forge/src/engine/tide_spent.rs#L27 "Spent")
- Payments an answer asks for go to the keyring only when its change is about to merge, each a `spend` event. [`userland/agent_forge/src/forge/pay.rs:31`](../../../userland/agent_forge/src/forge/pay.rs#L31 "pay")
- The loop writes an agent feed the City reads live, in a `no_std` codec that refuses an out-of-range body. [`userland/agent_forge/src/forge/feed.rs:33`](../../../userland/agent_forge/src/forge/feed.rs#L33 "said"), [`userland/nonos_agentfeed/src/feed_read.rs:31`](../../../userland/nonos_agentfeed/src/feed_read.rs#L31 "read_feed")
- `forge export` lays a shipped Rust run out as an app `nonos dev build` builds offline, granting nothing beyond `run`. [`userland/agent_forge/src/forge/export.rs:48`](../../../userland/agent_forge/src/forge/export.rs#L48 "export")
- `forge bench` counts finished projects per hour of wall time; `forge report <runs>` tells each run, every claim beside the record of the log that says it. [`userland/agent_forge/src/bench/report.rs:103`](../../../userland/agent_forge/src/bench/report.rs#L103 "per hour"), [`userland/agent_forge/src/cli/overnight.rs:45`](../../../userland/agent_forge/src/cli/overnight.rs#L45 "report")
- `agent_tokens` turns agent text into engine tokens, message bodies with special tokens off. [`userland/agent_tokens/src/chat.rs:31`](../../../userland/agent_tokens/src/chat.rs#L31 "chat")

### The task graph

- `agent_graph` reads `nonos-taskgraph 1` and refuses an unknown line, a cycle, a task that may write a sealed folder, an unproved sealed test and limits over budget; its rules (sealed write, merge, loop guard, rewind) are pure functions. [`userland/agent_graph/src/rules/write.rs:50`](../../../userland/agent_graph/src/rules/write.rs#L50 "write_allowed"), [`userland/agent_graph/src/rules/merge.rs:38`](../../../userland/agent_graph/src/rules/merge.rs#L38 "may_merge")
- Replay folds a graph and its records and refuses any move the ABI does not allow. [`userland/agent_graph/src/replay/task.rs:29`](../../../userland/agent_graph/src/replay/task.rs#L29 "apply")

### The flight recorder and recovery

- Every event is offered to the replay first and written only if it takes it, to the NTGE log and the NEVL v1 log (a SHA-256 chain, sealed every 256 records), so the logs of a run always replay. [`userland/agent_forge/src/forge/recorder.rs:35`](../../../userland/agent_forge/src/forge/recorder.rs#L35 "Recorder"), [`userland/agent_forge/src/nevl/writer.rs:28`](../../../userland/agent_forge/src/nevl/writer.rs#L28 "SEAL_EVERY")
- A failed attempt is rewound with what failed; a coder stuck on a repeat is asked of the larger coder; the loop guard ends a task that repeats its failure. [`userland/agent_forge/src/forge/guard.rs:44`](../../../userland/agent_forge/src/forge/guard.rs#L44 "guard"), [`userland/agent_forge/src/forge/heat.rs:43`](../../../userland/agent_forge/src/forge/heat.rs#L43 "asked_of"), [`userland/agent_graph/src/rules/guard.rs:50`](../../../userland/agent_graph/src/rules/guard.rs#L50 "loop_ended")
- A retry goes on from the failed attempt that came nearest to passing, kept in the run folder. [`userland/agent_forge/src/forge/nearest.rs:66`](../../../userland/agent_forge/src/forge/nearest.rs#L66 "nearest")
- A run the machine stopped goes on from its log, the stopped attempt put back; `forge run <folder>` resumes when code and model files are unchanged and starts anew otherwise; an answer given before the stop is taken from `talk/` at no tokens. [`userland/agent_forge/src/forge/resume.rs:42`](../../../userland/agent_forge/src/forge/resume.rs#L42 "resume_project"), [`userland/agent_forge/src/forge/left.rs:46`](../../../userland/agent_forge/src/forge/left.rs#L46 "run_folder"), [`userland/agent_forge/src/forge/kept.rs:40`](../../../userland/agent_forge/src/forge/kept.rs#L40 "kept")

### The thought

- In the kernel, `fork` gives a child a share of every parent page, copying and allocating none; a fork can only narrow its grants, and recall keeps a record only when a grant covers its label. [`src/thought/kv/fork.rs:26`](../../../src/thought/kv/fork.rs#L26 "fork"), [`src/thought/grant/narrow.rs:27`](../../../src/thought/grant/narrow.rs#L27 "narrow"), [`src/thought/grant/recall.rs:34`](../../../src/thought/grant/recall.rs#L34 "recall")
- In the engine, a session cache forks the same way, and a session moves as an image (`depart`, `arrive`, `arrive_on` for a shared prefix, `depart_from` asleep) with the tokens and receipt it would have made. [`userland/tide_engine/src/kv/fork.rs:30`](../../../userland/tide_engine/src/kv/fork.rs#L30 "fork"), [`userland/tide_engine/src/engine/leave.rs:31`](../../../userland/tide_engine/src/engine/leave.rs#L31 "depart"), [`userland/tide_engine/src/engine/depart.rs:34`](../../../userland/tide_engine/src/engine/depart.rs#L34 "arrive")
- `tide-fork` forks a 32,768-position cache in the shape of coder-1.5b (896 MiB of f16 KV); TH-1 records best 0.25 µs and worst 23.36 µs over 200 forks, 0 bytes copied, on a 4-vCPU x86-64 cloud guest at 91c0989ed (host run, not booted). [`userland/tide_bench/src/bin/tide_fork.rs:33`](../../../userland/tide_bench/src/bin/tide_fork.rs#L33 "main")

### The bot and self-improvement

Rows BOT1 to BOT20, T24 and S-1 to S-5 of [bot.md](../0.9.4/bot.md) are all open; no code for the bot or the overnight speed lab is on main. The night drafter of Tide ([tide.md](tide.md)) is the one self-training part in the tree, under row B-10, open.

## Changed

None of the forge, the task graph, the agent feed or `src/thought` existed at 0.9.3.5; there is no earlier behaviour to change.

## Status and limits

From [ai.md](../0.9.4/ai.md), [bot.md](../0.9.4/bot.md) and [0.9.4-gates.md](../0.9.4-gates.md). No row here has passed. The forge is a host program in this release.

- C-1, C-2, C-3, C-4 (121 tests in `agent_forge_proofs`), C-8, C-10: built. Each is open on a booted image; C-8 still spends the attempt a stop cut, and C-10 has no signed receipt per run.
- C-5, C-6, C-7, C-9: open. Gates C1: built (rules proved in Lean); C2: built (10 of 50 on small models); C3 to C7, I4 to I7: open.
- TH-2, TH-4: built. TH-1, TH-3, TH-5: open (no kernel caller of `src/thought/kv`; the kernel keeping an image across a boot). TH-6: partial. Gates TH1 to TH6: open.
- BOT1 to BOT20, T24, S-1 to S-5: open.

## Check it yourself

```sh
cargo test --release --manifest-path userland/agent_forge_proofs/Cargo.toml
cargo test --release --manifest-path userland/agent_graph_proofs/Cargo.toml
cargo test --release --manifest-path userland/kernel_proofs/Cargo.toml -- thought_kv thought_grant
cargo test --release --manifest-path userland/tide_engine_proofs/Cargo.toml -- kv_fork moved
cargo run --release --manifest-path userland/tide_bench/Cargo.toml --bin tide-fork
cargo build --release --locked --manifest-path userland/agent_forge/Cargo.toml
```
