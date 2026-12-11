# Build software with local agents

Give a prompt and the tests that decide it; approve the tests once; local models plan the work, write the code, test it, review it and ship it, offline, each step recorded so anyone can check it.

Not yet on the desktop in this release: the forge runs as a host program, `forge`, with its boxes built from the host kernel namespaces in the shape of [a NONOS box](linux-box.md).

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
      --models <models file> --server <llama-server> [--tools <dirs>] [--repo <repo>]
```

- A planner (DeepSeek by default) splits the project into tasks: the task graph of `abi/task_graph.md`, which is refused if any task could write a sealed test.
- The coder of each task (Qwen2.5-Coder) works in its own worktree, in a box where only its own folders are writable, the sealed tests read-only, and nothing else of the machine, and no network, is in reach. A write outside its folders is refused and recorded.
- The sealed tests that bind the change run in the box; a tester (Qwen3) adds its own tests; a reviewer reads the diff. A change merges only when its tests are green and the reviewer approves it.
- A failed attempt is put back to the last green tree and the coder is shown what it wrote and what failed. Repeating a failure twice ends the task, as do its token, time and attempt limits.
- An agent may pay only within the NOX limit of its task and to the recipients its owner allowed, and only for a change that merges; anything else is refused and kept in a refusal log. A `forge` run on a host checks this with `HostKeyring`, the allowance table and refusal log of the keyring capsule, held in the process of the forge itself: it counts payments exactly as the capsule does, but it is not the keyring, holds no wallet key, signs no transaction and pays nothing on any chain. On NØNOS the keyring capsule holds the allowances, and no caller may ask it to pay yet (`userland/capsule_keyring/README.md`).
- A run that was interrupted, by a crash or a power cut, goes on with `--resume on`: the forge replays its log, puts the attempt it stopped in back to its base (it still counts as an attempt), and carries on from there, telling the next attempt why the last one failed. A log that does not replay is not resumed.
- Each run keeps `models.lock` in its folder: for each role, the name of the model, its engine (llama or tide), and the SHA-256 of its file and of any LoRA adapter. A run resumed with other models than those is refused.
- When every task has merged, the project ships: `package/` holds the tree and a manifest naming the graph, the seal root, the tree and the logs by their hashes. `package/RECEIPT_LINKS.json` holds what the run knows of its receipt chain (`abi/receipt_chain.md`): link 1, the tests you approved; link 2, the tree; and link 6, every sealed test run once more on that tree, with the event log that covers the run.
- With `--machine <id> --release <imageId> --attestation <n> --chain <id> [--bond <address>]`, the ship is also asserted by your bonded machine: a RECEIPT Statement (`abi/NOX_WORK_V1.md` section 4) whose body is the package hash, signed by the keyring with the machine operator key (`--operator <key file>` on the host), in `package/RECEIPT.json`. If the keyring will not sign, the run does not ship.

Naming the reviewer `sealed` (`--reviewer sealed`) makes the sealed tests the only judge: no model reviews, and a change whose sealed tests pass merges. That is how a proof is built, where the Lean check is the review.

The models file names each model and its engine, one per line: `<name> <gguf>` for the llama.cpp server, `<name> <gguf> <lora gguf>` with a fine-tuned adapter, `<name> tide <gguf>` for Tide, the NONOS engine. Any role can be served by Tide, the coder too: name a Tide model with `--coder <name>`. Each answer Tide gives carries its engine receipt, kept in the talk of the run beside the answer. Tide reads GGUF tensors of type F32, F16, Q8_0, Q4_0, Q5_0, Q5_1, Q2_K, Q3_K, Q4_K, Q5_K and Q6_K, the types stock K_M, K_S and low-bit files mix (`userland/tide_engine/src/quant/ty.rs`); a file with any other type is refused when it loads (`UnknownTensorType`). `--tools` binds toolchains such as the Rust one into every box, read-only.

## Read what happened

```
forge replay <run> [--events on]         the log of the run, checked and folded, event by event
forge verify <run>                       a shipped run and its receipt, checked from its files
```

`forge verify` takes nothing on the word of the run: the log must replay to `shipped`, the tree on disk must be the one the manifest names, the package hash is recomputed from the graph, the seal root, the tree, the approver and the log before the ship, and the receipt must be a RECEIPT of that package whose signature recovers to the signer it names.

A run leaves `log.ntge` (every step, each linked to the one before, refused if any record is a move the rules do not allow), `log.nevl` (the same run in the event log the city draws, `abi/event_log.md`), every exchange with a model in `talk/` with the Tide receipt for each answer, the worktree of each attempt, and the verified examples.

## Learn and measure

```
forge examples <runs> <out.jsonl>        every example a replayed log vouches for
python3 tools/nonos-agent-learn.py ...   a LoRA adapter trained on them, on this machine
forge bench benchmarks/autonomy <runs> --approver <key> ...
forge pack <out> --adapter <gguf> --base <gguf> --examples <jsonl> \
      --suite benchmarks/autonomy --scored <runs> --baseline <runs>
```

The autonomy benchmark is fifty projects, from one function to a server with its client. A project counts only when its shipped package, laid out afresh, passes every sealed test in the box.

`forge pack` makes an adapter a skill pack (`abi/skill_pack.md`): the adapter, its examples, and its claim, the held-out projects it raised or did not, graded again from their packages. The hash of the pack and that of the claim are what a NOX listing names.

## Give a fix back

```
forge apply <project> <run> --repo <repo>
```

writes the files a shipped run changed under its `BASE` paths back into the repository, and nothing else. `benchmarks/nonos-builds-nonos/` holds real defects of this tree as projects.

## See also

- [Run a program in a box](linux-box.md)
- [Local model](local-ai.md)
