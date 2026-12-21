# Build software with local agents

Give a prompt and the tests that decide it; approve the tests once; local models plan the work, write the code, test it, review it and ship it, offline, each step recorded so anyone can check it.

Not yet on the desktop in this release: the forge runs as a host program, `forge`, with its boxes built from the host kernel namespaces in the shape of [a NONOS box](linux-box.md).

## From a prompt

```
forge new "<what you want>" [<folder>]   the spec, the tests and the plan, one approval, then the build
forge run <folder>                       the same folder built again, after you edited it
```

The commands of this page are the arms of `main` ([main.rs:54](../../userland/agent_forge/src/main.rs#L54-L84 "seal")).

`forge new` needs no other flag. It takes the models of the class of this machine from `~/.nonos/models` ([models.rs:50](../../userland/agent_forge/src/cli/models.rs#L50 ".nonos/models")) ([`abi/engine.toml:379`](../../abi/engine.toml#L379 "agents_v1"), `[agents_v1]`), asks the model of the planner for the specification, the acceptance tests and the plan, and prints them with the seal root. Type `yes` or `y` and it builds ([new.rs:84](../../userland/agent_forge/src/cli/new.rs#L84 "yes")); anything else stops, with nothing built and the tests kept for you to read. With no folder named, the folder is named from the first words of the prompt ([new.rs:110](../../userland/agent_forge/src/cli/new.rs#L110 "first words")); a folder that already holds files is refused ([new.rs:48](../../userland/agent_forge/src/cli/new.rs#L48 "is not empty")).

The prompt names the language: a shell script (`a shell script`, `POSIX sh`, a name ending `.sh`), JavaScript for Node (`JavaScript`, `Node`, a name ending `.js`) or Python, which a prompt that names no language gets ([`userland/agent_forge/src/agents/lang.rs:23`](../../userland/agent_forge/src/agents/lang.rs#L23 "Lang")). The tests are written in that language and you read them before you approve, so a language read wrongly is seen before anything is built.

The folder is an ordinary one. When the build ships, the files the agents wrote are laid out in it beside `PROMPT` and `tests/sealed/`, and they are yours to edit:

- `PROMPT`, `tests/sealed/`: what you asked for and the tests you approved.
- the code, for example `src/`: written by the build, read back as the starting code of the next one.
- `hall/`: the plan you approved, the models it pinned and its log.
- `.forge/run-1`, `.forge/run-2`, ...: each build, whole, for `forge replay` and `forge verify`.
- `.forge/approved`: the seal root you approved.

While it works, each step is told on the error stream with the time since the command began: the plan, each attempt of each task, each file written, each test passed or failed, the review, the merge and the ship ([`userland/agent_forge/src/forge/progress.rs:27`](../../userland/agent_forge/src/forge/progress.rs#L27 "feed_line")). The lines are made from the records the logs of the run keep, so they tell the same story. `--quiet on` says nothing ([watch.rs:19](../../userland/agent_forge/src/cli/watch.rs#L19 "--quiet")).

`forge run <folder>` runs the sealed tests on the folder as it is now. If they all pass there is nothing to build and it says so. If you changed the code and a test fails, the agents start from your code and repair it. If you changed a sealed test, or added one, the seal root is no longer the one you approved: the tests are shown and asked again before anything is built. A build that does not ship leaves the folder as it was.

The approval is recorded under a key that names you in the log of each run, `~/.nonos/forge/approver` ([approver.rs:35](../../userland/agent_forge/src/cli/approver.rs#L35 "approver")), made the first time it is needed; it signs nothing and is no secret. `--approver <key>` names another.

## A project

A project is a folder:

- `PROMPT`: what you want, in plain words.
- `tests/sealed/`: the acceptance tests. They are the specification: the agents ship what passes them, and no agent can change them.
- `BASE`, optionally: paths in a repository the work starts from, one per line, when the project changes existing code rather than writing new code.

## Approve the tests

```
forge hall <goal file> <project> ...    the town hall: the spec, the sealed tests and the plan
forge spec <prompt file> <project> ...   the model of the planner writes the project from your prompt
forge check <project> <scratch>          the sealed tests, run on the code the project starts from
forge seal <project>                     the seal root: the hash of exactly these tests
```

`forge spec` asks the model of the planner for a specification and a file of acceptance tests, and keeps them only if the tests parse and fail with no code at all, run in the box; otherwise it asks again with the reason. It writes `PROMPT` (your words, then the specification) and `tests/sealed/`, and prints the tests and their seal root. Read them before you approve: they are what will be built.

`forge hall` does what `forge spec` does and then asks the planner for the plan that will build it, before you approve: it prints each task above the tests and their seal root, and keeps the plan, the models it pinned and a NEVL log in `<project>/hall/`, which the city draws as the blueprint on the table of the hall. `forge run` on such a project builds that plan rather than planning again, and refuses it if the sealed tests changed after the hall made it.

`forge check` shows each test failing for the reason the prompt gives; a test that already passes asks for nothing. Your one approval is the seal root, given to `forge run` as `--approve`. Everything after it runs alone.

## Run it

```
forge run <project> <run> --approve <seal root> --approver <your key> \
      --models <models file> --server <llama-server> [--tools <dirs>] [--repo <repo>] [--city <folder>]
```

- A planner (DeepSeek by default, [config.rs:33](../../userland/agent_forge/src/cli/config.rs#L33-L34 "deepseek")) splits the project into tasks: the task graph of `abi/task_graph.md`, which is refused if any task could write a sealed test.
- The coder of each task (Qwen2.5-Coder) works in its own worktree, in a box where only its own folders are writable, the sealed tests read-only, and nothing else of the machine, and no network, is in reach. A write outside its folders is refused and recorded.
- The sealed tests that bind the change run in the box; a tester adds its own tests, once for each task; a reviewer reads the diff. A change merges only when its sealed tests are green and the reviewer approves it. A failing test of the tester is evidence the reviewer weighs; one the coder was told of that fails the next change too is set aside.
- A failed attempt is put back to the last green tree and the coder is shown what it wrote and what failed ([again.rs:60](../../userland/agent_forge/src/forge/again.rs#L60 "twice")). Repeating a failure twice ends the task, as do its token, time and attempt limits.
- An agent may pay only within the NOX limit of its task and to the recipients its owner allowed, and only for a change that merges; anything else is refused and kept in a refusal log. A `forge` run on a host checks this with `HostKeyring` ([host.rs:32](../../userland/agent_forge/src/purse/host.rs#L32 "HostKeyring")), the allowance table and refusal log of the keyring capsule, held in the process of the forge itself: it counts payments exactly as the capsule does, but it is not the keyring, holds no wallet key, signs no transaction and pays nothing on any chain. On NØNOS the keyring capsule holds the allowances, and no caller may ask it to pay yet (`userland/capsule_keyring/README.md`).
- A run that was interrupted, by a crash or a power cut, goes on with `--resume on`: the forge replays its log, puts the attempt it stopped in back to its base (it still counts as an attempt), and carries on from there, telling the next attempt why the last one failed. A log that does not replay is not resumed.
- A folder made by `forge new` needs no flag for this: `forge run <folder>` goes on in the run that was stopped, when the code in the folder and the model files are the ones that run started with ([`userland/agent_forge/src/forge/left.rs:46`](../../userland/agent_forge/src/forge/left.rs#L46 "run_folder")). Code changed since, other model files, or a log that does not replay start a new run from the folder as it is. An answer the coder had given before the stop is not asked for twice: the attempt that follows takes it from `talk/` at no tokens when it asks the same question ([`userland/agent_forge/src/forge/kept.rs:40`](../../userland/agent_forge/src/forge/kept.rs#L40 "kept")), so a change that was stopped in its tests or its review is not lost.
- Each run keeps `models.lock` in its folder ([pins.rs:124](../../userland/agent_forge/src/cli/pins.rs#L124 "models.lock")): for each role, the name of the model, its engine (llama or tide), and the SHA-256 of its file and of any LoRA adapter. A run resumed with other models than those is refused.
- When every task has merged, the project ships: `package/` holds the tree and a manifest naming the graph, the seal root, the tree and the logs by their hashes. `package/RECEIPT_LINKS.json` holds what the run knows of its receipt chain ([links.rs:84](../../userland/agent_forge/src/forge/links.rs#L84 "RECEIPT_LINKS.json")) (`abi/receipt_chain.md`): link 1, the tests you approved; link 2, the tree; and link 6, every sealed test run once more on that tree, with the event log that covers the run.
- With `--machine <id> --release <imageId> --attestation <n> --chain <id> [--bond <address>]`, the ship is also asserted by your bonded machine: a RECEIPT Statement (`abi/NOX_WORK_V1.md` section 4) whose body is the package hash, signed by the keyring with the machine operator key (`--operator <key file>` on the host), in `package/RECEIPT.json`. If the keyring will not sign, the run does not ship.
- With `--city <folder>` (`/home/.city` on NØNOS), a run that ships also keeps its whole `log.nevl` in that folder as `<package hash>.nevl`, for the city to replay ([`userland/capsule_city/src/city/recordings.rs:32`](../../userland/capsule_city/src/city/recordings.rs#L32 "MAX_LOG")). A file of that name already there is left as it was, and a log over 64 MiB, the most the city opens ([recordings.rs:32](../../userland/capsule_city/src/city/recordings.rs#L32 "MAX_LOG")), is refused rather than cut ([city.rs:31](../../userland/agent_forge/src/forge/city.rs#L31 "CITY_LOG_LIMIT")); either way the run has shipped and says what became of its log ([`userland/agent_forge/src/forge/city.rs:31`](../../userland/agent_forge/src/forge/city.rs#L31 "CITY_LOG_LIMIT"), [`userland/agent_forge_proofs/src/tests/city_tests.rs:37`](../../userland/agent_forge_proofs/src/tests/city_tests.rs#L37 "test")).
- `forge export <run> <app> --name <name>` lays out a shipped Rust run as an app that `nonos dev build` builds (`docs/using/build-an-app.md`): the `src/` of its package, an `app.manifest` that needs only `run`, a `Cargo.toml` and `Cargo.lock` with no dependencies so the build is offline, and the NØNOS target of the Rust template. What the app needs beyond `run` is for you to add. A run with no package, a tree that is not a Rust program with a main of its own, a dependency table that names a crate, a name `nonos dev` refuses, or an app folder already there is refused. It prints a store description that says where the app came from, its seal root and package hash; listing it is still `nonos dev publish` and your approval on screen ([`userland/agent_forge/src/forge/export.rs:48`](../../userland/agent_forge/src/forge/export.rs#L48 "export"), [`userland/agent_forge_proofs/src/tests/export_tests.rs:29`](../../userland/agent_forge_proofs/src/tests/export_tests.rs#L29 "MAIN")).

Naming the reviewer `sealed` (`--reviewer sealed`) makes the sealed tests the only judge ([review.rs:42](../../userland/agent_forge/src/forge/review.rs#L42 "SEALED_JUDGE")): no model reviews, and a change whose sealed tests pass merges. That is how a proof is built, where the Lean check is the review.

The models file names each model and its engine, one per line: `<name> <gguf>` for the llama.cpp server, `<name> <gguf> <lora gguf>` with a fine-tuned adapter, `<name> tide <gguf>` for Tide, the NONOS engine. Any role can be served by Tide, the coder too: name a Tide model with `--coder <name>`. Each answer Tide gives carries its engine receipt, kept in the talk of the run beside the answer. Tide keeps the last prompt it answered in its cache and runs only the tokens after the head the next prompt shares with it, so an attempt asked again with the same task, tests and code reads those from the cache: the answer is the one a fresh engine gives, and the receipt names the head as its prefix ([`userland/agent_forge/src/engine/tide_cache.rs:35`](../../userland/agent_forge/src/engine/tide_cache.rs#L35 "fresh"), [`userland/agent_forge_proofs/src/tests/tide_cache_tests.rs:28`](../../userland/agent_forge_proofs/src/tests/tide_cache_tests.rs#L28 "task")). Tide reads GGUF tensors of type F32, F16, Q8_0, Q4_0, Q5_0, Q5_1, Q2_K, Q3_K, Q4_K, Q5_K and Q6_K, the types stock K_M, K_S and low-bit files mix ([`userland/tide_engine/src/quant/ty.rs:19`](../../userland/tide_engine/src/quant/ty.rs#L19 "GgmlType")); a file with any other type is refused when it loads (`UnknownTensorType`, [tensor.rs:51](../../userland/tide_engine/src/gguf/tensor.rs#L51 "UnknownTensorType")). `--tools` binds toolchains such as the Rust one into every box, read-only.

## Read what happened

```
forge replay <run> [--events on]         the log of the run, checked and folded, event by event
forge verify <run>                       a shipped run and its receipt, checked from its files
forge report <runs>                      every run under a folder, each claim with its record
```

`forge verify` ([main.rs:80](../../userland/agent_forge/src/main.rs#L80 "verify")) takes nothing on the word of the run: the log must replay to `shipped`, the tree on disk must be the one the manifest names, the package hash is recomputed from the graph, the seal root, the tree, the approver and the log before the ship, and the receipt must be a RECEIPT of that package whose signature recovers to the signer it names.

A run leaves `log.ntge` (every step, each linked to the one before, refused if any record is a move the rules do not allow), `log.nevl` (the same run in the event log the city draws, `abi/event_log.md`), every exchange with a model in `talk/` with the Tide receipt for each answer, the worktree of each attempt, and the verified examples.

## Learn and measure

```
forge examples <runs> <out.jsonl>        every example a replayed log vouches for
python3 tools/nonos-agent-learn.py ...   a LoRA adapter trained on them, on this machine
forge bench benchmarks/autonomy <runs> --approver <key> ...
forge pack <out> --adapter <gguf> --base <gguf> --examples <jsonl> \
      --suite benchmarks/autonomy --scored <runs> --baseline <runs>
```

The autonomy benchmark is fifty projects ([README.md:3](../../benchmarks/autonomy/README.md#L3 "Fifty")), from one function to a server with its client. A project counts only when its shipped package, laid out afresh, passes every sealed test in the box.

`forge pack` makes an adapter a skill pack (`abi/skill_pack.md`): the adapter, its examples, and its claim, the held-out projects it raised or did not, graded again from their packages. The hash of the pack and that of the claim are what a NOX listing names.

## Give a fix back

```
forge apply <project> <run> --repo <repo>
```

writes the files a shipped run changed under its `BASE` paths back into the repository, and nothing else ([apply.rs:45](../../userland/agent_forge/src/forge/apply.rs#L45 "apply")). `benchmarks/nonos-builds-nonos/` holds real defects of this tree as projects.

## See also

- [Run a program in a box](linux-box.md)
- [Local model](local-ai.md)
