# 0.9.4 rows: the AI computer

Roadmap: [tide.md](../../roadmap/tide.md),
[thought.md](../../roadmap/thought.md), [agents.md](../../roadmap/agents.md),
[memory.md](../../roadmap/memory.md), [mesh.md](../../roadmap/mesh.md).

## The engine

CPU only, against llama.cpp (and MLX on the M5) on the same machine, same
model file and quantisation. The current figures, class by class, with
their commands: [docs/userland/tide/measured.md](../../userland/tide/measured.md). A mixture larger than
memory, Qwen3-30B-A3B Q4_K_M (18.6 GB) on the same 15 GiB guest, 4
threads, three interleaved pairs of 64 decoded tokens: Tide streamed,
4096 MiB of units held and an 8192 MiB expert cache reading the next
layer predicted experts ahead (`tide-run MODEL 100,200,300,400 65 4 best
streamed held=4096 cache=8192 predict`), 3.06 tokens per second;
the AMX of llama.cpp build, the file mapped and its weights not repacked
(`llama-bench -p 0 -n 64 -t 4 --repack 0`), 3.66 (0.84x).

| Row | Gate | Area | Status |
|---|---|---|---|
| B-1 | decode tokens per second at or above llama.cpp on every machine class (existing T23). x86-64 KVM guest (Xeon @ 2.10GHz), 4 threads, qwen2.5-coder-1.5b-instruct Q4_K_M, each class against the llama.cpp 00af635 build for its instructions, three interleaved pairs at 52d4ef64f0: avx2 21.7 against 19.4 tokens per second (1.12x), avx512 23.6 against 18.1 (1.30x), vnni 25.6 against 18.7 (1.37x), amx 28.3 against 18.2 (1.55x); commands and builds in [docs/userland/tide/measured.md](../../userland/tide/measured.md). Open: the Arm classes on a real core | engine | failing |
| B-2 | prefill tokens per second at or above llama.cpp on every class. Same machine, model and method as B-1, prompts of 128, 512 and 2048 tokens: avx2 1.24x, 1.24x, 1.27x; avx512 1.08x, 1.17x, 1.10x (128 tokens at 307c2f5e76, six pairs); vnni 1.40x, 1.38x, 1.28x; amx 1.25x, 1.19x, 1.08x; figures in [docs/userland/tide/measured.md](../../userland/tide/measured.md). Open: the Arm classes on a real core | engine | failing |
| B-3 | time to first token at or below llama.cpp. One session, the model loaded, the time from the submission of a prompt to its first greedy token: `tide-run` prefill time (the forward pass, the last row logits and the sample) against `llama-bench -p N -n 0`, whose prompt pass computes the last row logits alone; same machine and model as B-1. Tide is first on every x86 class at 128, 512 and 2048 tokens; seconds in [docs/userland/tide/measured.md](../../userland/tide/measured.md). Open: the Arm classes | engine | failing |
| B-4 | joules per token at or below llama.cpp (R5). Method: `tools/nonos_tide_ladder` reads the CPU package RAPL counters of the host (`/sys/class/powercap/intel-rapl:*`, Intel and AMD Zen, the wrap undone of each counter) every 0.5 s while Tide runs booted on its tier, and around each `llama-bench` run at the same memory cap and thread count; decode joules per token is the mean package power over a run divided by its decode tokens per second (`energy.py`, `compare.py`). The window of Tide is its timed gate run; llama.cpp is its whole run, loading included, so the mean power of llama.cpp counts its idle load as well. A host whose counters are absent or unreadable gives no figure, never an estimate: the x86-64 KVM guest of B-1 to B-3 has no powercap tree and its `power/energy-psys` event reads 0 J, so B-4 needs a bare-metal host | engine | open |
| B-5 | every kernel at 80% of the measured limit: AVX2, AVX-512, VNNI, AMX (existing T16). Measured: decode reads Q6_K at 88% to 90% of read bandwidth on avx512, vnni and amx, Q4_K at 79% to 83% there and 73% on avx2, Q8_0 at 82% to 92%; the prefill tile kernels at 28% to 42% of the multiplier for Q4_K on the vector classes and 8% on amx; table and gaps in [docs/userland/tide/measured.md](../../userland/tide/measured.md). Open: every kernel short of 80% | engine | open |
| B-6 | the same on NEON, SVE2 and SME2 | engine | open |
| B-7 | weights streamed from NVMe at 90% of the rated read of the drive. Method in [measured.md](../../userland/tide/measured.md#streaming-from-the-drive-b-7): `tide-run ... streamed` prints the GB/s Tide reads while decoding, `tide-drive` the O_DIRECT rate of the file and the drive model for its rated read. Open: the run on a machine with the NVMe drive itself | engine | open |
| B-8 | layer n+1 read while layer n computes; experts read only when routed and predicted ahead | engine | built |
| B-9 | speculative waves; self-drafting (1.93x on a small model) on every class. On main: a draft model proposes the next tokens and one wave of the large model checks them (`userland/tide_engine/src/engine/draft.rs`), and a model drafts for itself by skipping layers (`userland/tide_engine/src/model/skip.rs`). Host proof (`cargo test --release` in `userland/tide_engine_proofs`): with a draft that always agrees and one that rarely does, and with a self-draft, every token is the one the plain run makes; only the number of waves changes (`userland/tide_engine_proofs/src/tests/speculative.rs`, `userland/tide_engine_proofs/src/tests/self_draft.rs`). Open: the speed-up measured on each class; no figure for it is on main | engine | built |
| B-10 | the nightly drafter, trained on verified work, signed as a model object (T11) | engine | open |
| B-11 | copy drafts from the project (T20). On main: a request may name source spans, the tokens that follow where the end of its context occurs in them are proposed, and the wave keeps only those it would make itself (`userland/tide_engine/src/engine/copy.rs`). Host proof (`userland/tide_engine_proofs/src/tests/copy.rs`): the output is the same with or without sources, greedy or sampled, a source that holds the answer saves waves, and a span the ABI does not allow is refused. Open: accepted tokens per pass measured on code, and the forge handing the files of a project in as sources | engine | built |
| B-12 | exact memoisation with sameness receipts (T22). On main: a deterministic request whose receipt inputs, token budget and stop tokens equal those of a finished one is answered from its tokens with no wave (`userland/tide_engine/src/engine/memo.rs`). Host proof (`userland/tide_engine_proofs/src/tests/memo.rs`): the answer carries the same receipt byte for byte, its record replays, the next request of the session continues as after a run, and other inputs or a request that is not deterministic are computed. Open: the hit rate on real work, and a booted run | engine | built |
| B-13 | deterministic mode: identical tokens on two machines of a class. On main: a deterministic request makes tokens that are a function of its receipt inputs alone, and a record of it replays in a fresh session (`userland/tide_abi/src/replay.rs`). Host proof (`userland/tide_engine_proofs/src/tests/machines.rs`): qwen3 and qwen2 shaped models with Q8_0, Q4_K and Q6_K weights and seeded sampling run on every kernel class the CPU has, and the digest of each output is pinned; a machine whose kernels or float handling differ fails the test. Open: the same digests on two booted machines of each class, and the Arm classes on a real core | engine | built |
| B-14 | the Hardware Oracle within 10% of exhaustive search (T15) | engine | open |
| B-15 | the GGUF header, its metadata and its tensor table fuzzed (`gguf_header`): a malformed header is refused, never a panic | engine | built |
| B-16 | Q4_K blocks fuzzed against ggml decode and the scalar class on every class the CPU runs, tiles included (`q4k_block`) | engine | built |
| B-17 | a models drive read by its pins fuzzed with a bit flipped anywhere: refused, or the bytes of the file itself (`pkg_models`) | engine | built |
| B-18 | the tile kernels read only inside the packed batch: a batch whose activations are not the rows' length is not tiled | engine | built |
| B-19 | every unsafe block and unsafe fn in the tide crates names its invariant, checked by `tide_unsafe` | engine | built |
| B-20 | no hand-written tide source file over 125 lines; a generated Unicode table may be longer | engine | built |
| B-21 | the tile path fuzzed with any kind, row and activation length, its inputs ending at a guard page (`tile_rows`): no read past them | engine | built |

## Small machines

Every class Tide serves fits the machine it is chosen on, with no GPU: the
classes, their floors and their members are `CLASSES` in
`userland/tide_engine/src/tiers/table.rs`, the models are pinned by
SHA-256 in [MODELS.md](../../../userland/tide_engine/MODELS.md), and
`tiers::choose` in `userland/tide_engine/src/tiers/choose.rs` picks the set
from the free memory `capsule_tide` reads (`userland/capsule_tide/src/memory.rs`).

| Row | Gate | Area | Status |
|---|---|---|---|
| B-S1 | the smallest class, 4g: x86-64 with AVX2, 2 cores, 4 GB RAM, no GPU; Tide serves it when at least 1,700 MiB is free. Held: coder-1.5b, qwen2.5-coder-1.5b-instruct-q4_k_m.gguf, 1,117,320,768 bytes, SHA-256 cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046, for 4 agents (3 resident, 64 MiB of KV each). Gate: booted in a 4 GB, 2-vCPU guest, the heap peak under 1,700 MiB and decode tokens per second recorded beside llama.cpp on the same guest | engine | open |
| B-S2 | the 8g class: 4 cores, 8 GB RAM, no GPU, at least 5,632 MiB free. Held: coder-7b, two parts of 3,993,201,376 and 689,872,288 bytes (SHA-256 89f120544682078148c5a86117de9af3a65c339111262f2d3ff01d80d48b14be and 0183b3c850cfa96c31082c3af0123115300d3f62798c4448fa8f57bd0eac05e0); streamed in a 384 MiB window: the planner r1-qwen-7b, 4,683,073,248 bytes (SHA-256 78272d8d32084548bd450394a560eb2d70de8232ab96a725769b1f9171235c1c); 8 agents. Gate: booted in an 8 GB, 4-vCPU guest, the heap peak under 5,632 MiB and tokens per second recorded per member | engine | open |
| B-S3 | the model set chosen by free memory: `tiers::choose(free_mib)` takes the largest class whose floor the free memory reaches and checks that every held model, window and KV cache fits, the reserve included; under 1,700 MiB free it refuses (`TooSmall`) and loads nothing, never paging. Host proof: `tide_engine_proofs` `tiers.rs` (each machine class gets its set, each fits the memory it is chosen at) and `tiers_refused.rs` (`choose(1699)` and `choose(0)` refused). Booted proof: a 3 GB guest refuses and a 4 GB guest serves 4g | engine | built |
| B-S4 | the browser model: SmolLM2-135M-Instruct Q4_K_M, 105,454,432 bytes, SHA-256 2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d, run by `userland/tide_wasm` in a browser tab on any machine; `check.sh` gives the native scalar tokens from the simd128 and the threaded module | engine | built |

## The records

Each published beside llama.cpp on the same machine, with a recorded run and
a receipt re-checkable byte for byte (R7). Rows R1-R10 are in
[tide.md](../../roadmap/tide.md); renting a machine for one is approved
before it runs.

| Row | Gate | Area | Status |
|---|---|---|---|
| B-R4 | R4: 70B for 32 agents on 16 GB (10 tokens per second aggregate), 8 agents on 8 GB | engine | built (run in progress) |
| B-R2 | R2: DeepSeek 671B on 16 GB, 2 tokens per second. Tide reads DeepSeek-V3 shaped files (sigmoid routing, low-rank query, split latent computed absorbed, `_mla` keys, IQ4_NL) and answered on Moonlight-16B-A3B, one of that shape, on the host ([measured.md](../../userland/tide/measured.md)); the record run is open | engine | open |
| B-R1 | R1: a 1T mixture-of-experts model on 16 GB, 1 token per second. Tide reads DeepSeek-V3 shaped files (sigmoid routing, low-rank query, split latent computed absorbed, `_mla` keys, IQ4_NL) and answered on Moonlight-16B-A3B, one of that shape, on the host ([measured.md](../../userland/tide/measured.md)); the record run is open | engine | open |
| B-R3 | R3: 405B dense serving 64 agents | engine | open |
| B-R8 | R8: a 30B MoE on 8 GB faster than llama.cpp with 32 GB. Run as `--r8` in [0.9.4-tide-ladder.md](../0.9.4-tide-ladder.md): Qwen3-30B-A3B streamed with its pinned fit in an 8 GB KVM guest, llama.cpp on the same file in a 32 GB KVM guest (`nonos-llama-guest.py --record r8`), both reading the model with O_DIRECT. Open: the run, its numbers and receipt | engine | open |

The evidence of B-R4, run 009, both sides in a 16 GB KVM guest with the model
read past the host page cache (`cache=none`, O_DIRECT):

| Field | Value |
|---|---|
| Commit | pending 009 |
| Image sha256 | pending 009 |
| Machine | pending 009 (CPU model, cores, RAM, drive) |
| NONOS command | `python3 tools/nonos-tide-ladder.py --image <image> --models <dir> --smp 8 --r4 --out target/tide-ladder-r4` |
| NONOS result | pending 009: r4.md 32-agent tokens/s together, the single session tok/s, `[TIDE-R4]` read rate, the heap line |
| llama.cpp command | `nix build .#llama-guest -o target/llama-guest && python3 tools/nonos-llama-guest.py --guest target/llama-guest --models <dir> --smp 8 --reps 1 --out target/tide-ladder-r4` |
| llama.cpp result | pending 009: r4-llama-guest.md pp512, tg128, and -npl 1,32 |
| Logs | pending 009: `16g-r4/serial.log`, `16g-r4/llama-guest.log` |
| Receipt | pending 009 |

## The thought

| Row | Gate | Area | Status |
|---|---|---|---|
| TH-1 | fork under 50 µs with zero copied bytes. The page rule is on main: `src/thought/kv/fork.rs` gives the child a share of each parent page, copying none and allocating none (`userland/kernel_proofs/src/thought_kv/tests.rs`, `isolation_tests.rs`). The engine forks a session cache the same way (`userland/tide_engine/src/kv/fork.rs`): the parent frozen and shared by both sides, each writing after the fork point alone (`userland/tide_engine_proofs/src/tests/kv_fork.rs`). `tide-fork` (`userland/tide_bench/src/bin/tide_fork.rs`) forks a 32,768-position cache in the shape of coder-1.5b, 896 MiB of f16 KV: on a 4-vCPU x86-64 cloud guest, this change on 91c0989ed (host run, not booted), best 0.25 µs and worst 23.36 µs over 200 forks, 0 bytes copied. Open: the measurement in the KVM guest and on the 8 GB laptop, and a kernel caller of `src/thought/kv` | kernel | open |
| TH-2 | 1,000 agents sharing one project prefix | kernel | open |
| TH-3 | sleep and wake across a reboot with the same next token | kernel | open |
| TH-4 | a thought moved between two machines mid-task. The engine side is on main: `Engine::depart` takes a session out of an engine as an image (its spec, its context and its request as it stands, closed by a SHA-256) and closes it there, and `Engine::arrive` opens it in another engine of the same model, which writes the cache again from the context (`userland/tide_engine/src/engine/depart.rs`, `moved.rs`, `moved_read.rs`). Host proof (`cargo test --release` in `userland/tide_engine_proofs`, `userland/tide_engine_proofs/src/tests/moved.rs`): a request moved after 0, 1, 4 or 9 waves makes the tokens and the receipt it would have made where it was, at 16, 8 and 4 bit caches, and so does the next request of the session; every changed byte and every cut of an image is refused, and an image of another model. Open: the engine.tide operation that carries the image, the link between two machines that moves it (row MS-3), a session on a shared prefix, and two booted machines | engine | built |
| TH-5 | every refusal recorded with its reason | kernel | open |
| TH-6 | Lean proof of fork isolation over the code that runs. Proved over a model of `src/thought/kv` (row F-14 of [formal.md](formal.md): `formal/Formal/Thought/Kv.lean`, `KvRun.lean`): spawn, fork, write, append and release keep the pool invariant, a fork child takes no free page, a write touches no other thought, and releasing every thought frees every page once. Open: not yet proved of the Rust itself | kernel | open |

## Agents

| Row | Gate | Area | Status |
|---|---|---|---|
| C-1 | the planner writes spec and tests; the user approves once; the tests are sealed (C4). `forge new "<prompt>" [<folder>]` (`userland/agent_forge/src/cli/new.rs`, `forge/new.rs`) asks the model of the planner for the specification, the sealed tests and the plan, shows them once, and on yes builds into an ordinary folder that `forge run <folder>` builds again (`forge/build.rs`, `forge/folder.rs`); the language of the suite (Python, shell, JavaScript) is read from the prompt (`agents/lang.rs`) and a suite is taken only if it parses and fails with no code (`forge/spec_judge.rs`); with no flags a run asks the models of its machine class (`abi/engine.toml`, `[agents_v1]`). Proofs with the scripted engine: `new_tests.rs`, `rebuild_tests.rs`, `folder_tests.rs`, `lang_tests.rs`, `spec_tests.rs`, `agents_tests.rs` in `userland/agent_forge_proofs/src/tests`. Open: no booted run (C-5); the forge is a host program in this release | engine | built |
| C-2 | one box per agent with its worktree alone (C5) | engine | built |
| C-3 | diffs, review and merge only on green. A change merges only when its bound sealed tests pass and the reviewer approves (`userland/agent_forge/src/forge/attempt.rs`); a tester is asked once for a task and its failing test is evidence, never a veto (`forge/extra.rs`, `tester_kept_tests.rs`); an edit of a file a failed attempt wrote is applied to that file (`forge/apply_last.rs`, `edit_last_tests.rs`). Open: no booted run | engine | built |
| C-4 | recovery from the flight recorder (C6, I5). A broken task recovers from what its failure said, a rejected change is rewound and retried, and the loop guard ends a task that repeats its failure (`userland/agent_forge_proofs/src/tests/recover_tests.rs`); a run cut off mid-log goes on from its flight recorder (`userland/agent_forge/src/forge/resume.rs`) and ships, a shipped run resumed asks nothing, and a log that does not replay is refused (`resume_tests.rs`, `resume_refusal_tests.rs`); `cargo test --release` in `userland/agent_forge_proofs`, 121 tests. Open: I5 on a booted image, the machine rebooted mid-task | engine | built |
| C-5 | C1 recorded on a booted image | engine | open |
| C-6 | the 50-prompt benchmark on each class, published (C2) | engine | open |
| C-7 | five times the finished tasks per hour of the best agent stacks (C3, CMP-AGT) | engine | open |
| C-8 | persistent agents across reboots. The forge side is on main: every run keeps a flight recorder, and a run the machine stopped goes on from its log with `--resume on`, the attempt it stopped in put back and the next one told why the last failed (`userland/agent_forge/src/forge/resume.rs`, `userland/agent_forge_proofs/src/tests/resume_tests.rs`). A folder made by `forge new` needs no flag: `forge run <folder>` goes on in the run that was stopped when the code and the model files are those it started with, and starts a new run when the run ended, the code changed, the model files differ or the log does not replay (`userland/agent_forge/src/forge/left.rs`, `userland/agent_forge_proofs/src/tests/left_tests.rs`, five proofs). The answer the coder gave before the stop is taken from `talk/` at no tokens when the next attempt asks the same question, so a change stopped in its tests or its review still ships (`userland/agent_forge/src/forge/kept.rs`, `userland/agent_forge_proofs/src/tests/kept_tests.rs`). Open: not yet run across the reboot of a booted image | engine | built |
| C-9 | the autonomy rate rises week over week (I4) | engine | open |
| C-10 | the morning report: every claim with a receipt (I6). `forge report <runs>` (`userland/agent_forge/src/cli/overnight.rs`, `overnight_run.rs`) tells every run under a folder: the approval, each task as it ended, the tokens and time used, and the package, each beside the number and link hash of the record of the log that says it. A log that does not read back or replay is refused whole, and a run counts as shipped only when its package is recomputed from its files as `forge verify` does. Host proof: `overnight_tests.rs` in `userland/agent_forge_proofs`, five tests (`cargo test --release`). Open: the report made on a booted image after a night of runs, and a signed receipt on each run (a run signs one only when it names a machine) | engine | built |

## Memory

| Row | Gate | Area | Status |
|---|---|---|---|
| M-1 | everything the user does remembered, encrypted per record. The store is on main: `Store` in `userland/nonos_memory` (`userland/nonos_memory/src/store.rs`) gives each text it is told the next record id and a key of its own, seals it and keeps it, with a word index, in the partition of its label (`userland/nonos_memory/src/part.rs`); a refused key or nonce keeps nothing, and a forgotten record leaves the keys, the sealed bytes and the index. Host proof (`cargo test --release`, `userland/nonos_memory/src/tests/store.rs`, six tests). Open: nothing writes to the store yet (the capture by the vault, the shell, the browser and the agents), the store is held in memory only, and its index is not sealed for a disk | engine | built |
| M-2 | recall filtered by the grants of the kernel before ranking. The filter is on main: `src/thought/grant` keeps a record only when a grant covers its label, and a fork can only narrow its grants (`userland/kernel_proofs/src/thought_grant/tests.rs`). The store ranks the same way: `Store::recall` (`userland/nonos_memory/src/recall.rs`) picks the partitions of the granted labels before a word is looked up, and over a thousand generated queries a store that also holds a label that is not granted answers exactly as one that never held it (`userland/nonos_memory/src/tests/recall.rs`). Open: no kernel caller of the filter yet, and no recall system call over `nonos_memory` | kernel | open |
| M-3 | the filter proved in Lean over the code that runs. Proved over a model of `src/thought/grant` (row F-15 of [formal.md](formal.md): `formal/Formal/Thought/Grant.lean`, `Recall.lean`): recall keeps a record exactly when the grants allow its label, in store order, and over any chain of forks a kept record is one the root keeps. Open: not yet proved of the Rust itself | kernel | open |
| M-4 | forgetting erases the key of the record; the record no longer decrypts. `userland/nonos_memory`: each record sealed with ChaCha20-Poly1305 under a random key of its own, the keys held once per label in a `KeyTable`; `forget` and `forget_label` drop the only copy and overwrite it. Host proof (`cargo test --release`, `userland/nonos_memory/src/tests/forget.rs`): a forgotten record or label opens under no key left in the table, tried on the AEAD directly, and every other record still opens. The table is sealed to the machine as one `nonos_vault` record (`seal_table`, `open_table`); after a forget the table sealed again no longer holds the key. Each sealed table carries a generation, and `open_table` refuses one below the TPM counter floor, so an older copy kept from before a forget no longer opens. Open: the capsule that reads and advances the counter, and a disk scan after forgetting (M3) | engine | built |
| M-5 | amnesic mode: nothing persists after a session. The store side is on main: `KeyTable::amnesic` in `userland/nonos_memory` gives and erases record keys as any table does, and `seal_table` refuses it with `Amnesic` before a byte is encoded, so no key of the session can be written to a disk; each key is overwritten when the table is dropped. Host proof (`cargo test --release`, `userland/nonos_memory/src/tests/amnesic.rs`, four tests): the table is refused empty, holding a record and after a forget; the session reads its own records while it lives; a record it sealed opens under no table a disk can hold; a table opened from a disk is never amnesic. Open: the login that marks a session amnesic, the capsule that holds the table, and the disk after shutdown showing no memory written (M4 of the memory roadmap) | engine | built |
| M-6 | an injected instruction in recalled text cannot widen a grant: attack suite row | kernel | open |

## The Mesh

| Row | Gate | Area | Status |
|---|---|---|---|
| MS-1 | two machines paired by a console code, local link only. The pairing is on main as a library: an X-Wing exchange, then an eight-digit code proved one digit a round under the exchanged key, so a machine in the middle gets one digit and no pair (`userland/tide_mesh/src/shows.rs`, `userland/tide_mesh/src/types.rs`, `userland/tide_mesh/src/tests/middle.rs`); every packet must come from a link-local address with hop limit 255 before it is read (`userland/tide_mesh/src/link.rs`, `userland/tide_mesh/src/tests/links.rs`). Host proofs in `userland/tide_mesh/src/tests`; [docs/userland/tide/mesh.md](../../userland/tide/mesh.md). Open: no transport over a NIC and no console prompt yet; not run on two booted machines | engine | built |
| MS-2 | a model split by layers by measured speed across the pair. On main as a library: `Split` runs layers `0..at` on one machine and the rest on the other, the hidden states crossing as their bits (`userland/tide_engine/src/engine/split.rs`, `userland/tide_mesh/src/states.rs`), and `split` puts as many layers on the faster machine as it has room for (`userland/tide_mesh/src/split.rs`). Host proof (`cargo test --release` in `userland/tide_engine_proofs`, `userland/tide_engine_proofs/src/tests/mesh_split.rs`): split after every layer of the test model, with the states crossing the sealed frames of a pair, the tokens and the receipt are those of the model in one place. Open: no machine measures itself yet, each machine does not yet keep a cache of its own layers, and nothing has run on two machines | engine | built |
| MS-3 | a thought moved mid-task to the other machine. On main as a library: the image `Engine::depart` makes is carried in sealed frames of the pair and gathered for `Engine::arrive` (`userland/tide_mesh/src/carry.rs`). Host proof (`cargo test --release` in `userland/tide_engine_proofs`, `userland/tide_engine_proofs/src/tests/mesh_move.rs`): a session moved over a pair after two waves makes the tokens and the receipt it makes when it stays, and a frame changed, lost or routed moves nothing. Open: not run between two booted machines | engine | built |
| MS-4 | backups to each other, restored | platform | open |
| MS-5 | a capture shows no Mesh traffic leaving the local link | release | open |
