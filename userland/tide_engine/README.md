# tide_engine

Tide is the engine behind `engine.tide` (`abi/engine.toml`,
`docs/abi/engine.md`): local inference for many patient agents rather than
one impatient person. It reads GGUF models in place, runs the transformer a
layer at a time over a batch of rows from many sessions, keeps each
session KV cache, and samples exactly as the ABI specifies.

It is `no_std` with `alloc` and owns no threads: the caller hands it a
`Pool`. A capsule and `tide_bench` on a host run the same code.

## Layout

| Module | What it holds |
|---|---|
| `gguf` | The header parsed from the first bytes of the file; strings, arrays and tensors stay ranges into it |
| `quant` | f16, Q8_0, Q4_K, Q6_K weights; Q8_0 and Q8_K activations; one dot product per row |
| `model` | the shape of the model, every layer tensors and the file span a layer covers, and where bytes live (`Store`) |
| `forward` | RMS norm, RoPE, batched matmul, causal attention, a layer, logits |
| `kv` | A session KV cache at 16, 8 or 4 bits a value, alone or on a shared prefix; truncation for refused drafts |
| `sample` | Greedy and seeded sampling, SplitMix64 draws by position |
| `kernels` | The hot loops once per CPU class: scalar, AVX2, AVX-512BW, AVX-512 VNNI; CPUID detection |
| `engine` | the semantics of the ABI: sessions, requests, waves, drafts, shared prefixes, receipts, status |
| `tide` | Streamed waves: the plan of units, the reader interface, the wave that reads unit i+1 while unit i computes |
| `pool` | The worker interface, and the serial pool |

## Why results do not depend on the batch

Every output element is computed whole by one worker, from the same inputs
in the same order, whatever else shares its batch and however many workers
run. A quantized dot product sums its integer products exactly and adds one
float term per block in block order, so a SIMD kernel that gets the integers
right gets the same bits as the scalar one. The attention f32 dot product
has one fixed order too (`forward::dot8`: eight running sums, multiply then
add, never fused, added pairwise), which an eight-lane register reproduces.
This is what deterministic waves rest on, and `tide_engine_proofs` shows it:
a row computed beside the row of another session, or by 1, 2, 3 or 8 threads,
has the same bits as the row alone, and a prompt run as one batch equals the
prompt run a token at a time.

## Gate M1: the core against llama.cpp

Qwen3-0.6B Q8_0 (`Qwen3-0.6B-Q8_0.gguf`, the pinned SHA-256
`9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031`),
five chat prompts, 64 greedy tokens each. The reference is llama.cpp at the
commit the Qwen guest pins (`00af63567a3ac073919be039db8492f229de5ffc`),
built for AVX2, run with flash attention off and on. The columns count
leading tokens that agree. Host: a 4-vCPU Xeon at 2.1 GHz.

| Prompt | Tide = llama.cpp (no FA) | Tide = llama.cpp (FA) | llama.cpp no FA = FA | Two runs equal | 4 threads = 1 |
|---|---|---|---|---|---|
| Write a C function that reverses a string in place. | 50/64 | 26/64 | 26/64 | yes | yes |
| Explain what a mutex is in two sentences. | 64/64 | 64/64 | 64/64 | yes | yes |
| Write a Python function that returns the n-th Fibonacci number. | 64/64 | 64/64 | 64/64 | yes | yes |
| List three prime numbers greater than 100. | 64/64 | 64/64 | 64/64 | yes | yes |
| Translate 'good morning' into French and German. | 64/64 | 64/64 | 64/64 | yes | yes |

Where Tide parts from llama.cpp, llama.cpp parts from itself sooner: on the
first prompt its two attention paths agree for 26 tokens, Tide and its
plain path for 50. Exact agreement with llama.cpp is not a goal, since its
float sums change with its own kernel choice; agreeing with itself across
runs, threads and batches is, and holds on every prompt.

Speed in this state, scalar kernels on 4 threads: prefill 30 to 40 tokens/s,
decode 8.7 to 9.3 tokens/s.

Llama, whose heads rotate adjacent pairs and whose Llama 3 files divide
the angle of each pair by a `rope_freqs` factor: Llama-3.2-1B-Instruct Q8_0
(`bartowski/Llama-3.2-1B-Instruct-GGUF`, 1321083008 bytes), the first
prompt above in the chat template of Llama 3, 128 greedy tokens. Tide gives
llama.cpp flash-attention tokens, all 128; the two attention of llama.cpp
paths part from each other at token 51, and Tide from its plain path at
the same token. Before Tide took Llama rotary layout it parted from
both at the first token. This is the layout the R1 Llama 70B planner
uses.

A model split across files: Qwen2.5-Coder-7B-Instruct Q4_K_M, the two
gguf-split parts the model set pins (digests checked), the ChatML prompt
"Write a C function that reverses a string in place." with a system
line, 64 greedy tokens. Tide gives the 64 tokens of llama.cpp, which both its
attention paths agree on. Streamed through the tide, the parts read as one
span, the receipts of two sampled sessions are the resident ones
(c2d2c227...), at 621 MiB peak memory for the 4.7 GB model.

Reproduce: `cargo build --release` in `userland/tide_bench`, then
`tide-run MODEL 151644,872,198,... 64 4` prints the token ids.

## Gate M2: kernels per CPU class

Every class computes the same bits as the scalar one, by construction: a
SIMD kernel forms the integer sum of each block exactly (no 16-bit step can
saturate: a weight is at most 128 in magnitude and an activation 127) and
hands it to the float steps in `kernels::fold`, which every class expands
from one definition. f16 is widened by F16C, which is exact. The proofs run
every class this CPU has against scalar on rows with every kind of tail and
on the most extreme weights, and the rows of the tiny model equal scalar on
each class; on the real model the four classes print the same 64 tokens.

Kernels alone (`tide-kernels`: a 3072 x 1024 matrix that stays in cache,
one thread, best of five runs, millions of weights per second), on the
4-vCPU Xeon (Sapphire Rapids class, AVX2, AVX-512, VNNI and AMX):

| Class | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|
| scalar | 3571 | 1765 | 2400 |
| avx2 | 13217 | 15023 | 14645 |
| avx512 (BW) | 8721 | 11269 | 6080 |
| vnni (AVX-512) | 8929 | 12816 | 5271 |
| amx (rows are those of AVX2) | 17599 | 15821 | 17923 |

The rows of a wave meet many activations at once (`tide-kernels`' second table:
the same matrix against 128 activations, sixteen rows a task as `matmul`
takes them, one thread, millions of weight-activation products a second):

| Class | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|
| scalar | 9030 | 4192 | 3125 |
| avx2 | 23910 | 42348 | 46411 |
| avx512 | 12732 | 35624 | 36559 |
| vnni | 10397 | 35835 | 41155 |
| amx (tiles) | 91773 | 93079 | 85806 |

Whole model, Qwen3-0.6B Q8_0, 4 threads, 64 tokens (`tide-run`), all four
printing token ids with the same digest:

| Class | Prefill tok/s | Decode tok/s |
|---|---|---|
| scalar | 39.1 | 10.2 |
| avx2 | 68.2 | 18.8 |
| avx512 | 35.2 | 17.2 |
| vnni | 35.9 | 18.3 |
| llama.cpp, AVX2 build, same host | | 26.8 |

The machine is shared and the figures move by up to a third between runs;
the order does not. On this host the 512-bit classes are slower than AVX2
for one row at a time, so AVX2 is the default (`kernels::best`); their
place is the batched kernels a wave runs. What remains for a hardware run:
the same tables on a desktop CPU without frequency limits, and SME on a
core that has it (below).

AMX (`x86_amx*`): TDPBSSD forms the exact integer sums of one block for
sixteen weight rows against sixteen activations in one instruction; the
batch is packed once per matmul (`kernels::pack`), the K-quants' sixteen
rows unpacked to bytes once per task, each sub-block sums scaled per row
in integers, and each block folded in sixteen lanes making the shared
the roundings of fold in its order. So AMX gives the bits of every other class:
the proofs check sixteen rows of each format against scalar for batches
1, 5, 16, 17 and 40, and on the models below every class prints the same
tokens. Linux grants the tile state only on request, so the host asks
(`arch_prctl(ARCH_REQ_XCOMP_PERM, XTILEDATA)`) and declares the class.
The XCR0 of the NONOS kernel holds x87, SSE and AVX state only
(`src/arch/cpu/init_cpu_features.rs`), so there the class stays
unavailable whatever a host declares, as AVX-512 does.
Tiles pay from 4 activations for Q8_0 and from 16 for the K-quants, which
unpack first (`kernels::tile_from`); below that, and for one row at a time,
the class runs the kernels of AVX2. Whole models, 4 threads, same host:

| Model | Prompt | avx2 prefill | amx prefill | Same tokens |
|---|---|---|---|---|
| Qwen3-0.6B Q8_0 | 256 | 86.6 tok/s | 155.1 tok/s | yes, and scalar |
| Qwen2.5-Coder-7B Q4_K_M (split) | 128 | 12.4 tok/s | 22.8 tok/s | yes |

Decode, one row a step, is unchanged (17.8 against 18.2 tok/s on 0.6B).
`tide-det` on the coder, 8 deterministic sessions of 16 tokens: all
outputs ae7bc10a on avx2 and on amx.

On AArch64 two tables: NEON (byte products widened to 16 bits and added in
pairs) and dot (SDOT, four byte products into each 32-bit lane), with f16
widened by FCVTL, which is exact. NEON is in every AArch64 build; whether
the CPU has SDOT is in a system register user code may not read on every
OS, so the host declares it (`kernels::declare`) from what its OS reports:
The hwcaps of Linux on a host, the CPU record of the kernel in NONOS. Under QEMU user
mode (`-cpu max`, which has SDOT, and `-cpu cortex-a53`, which lacks it)
the proofs pass on both tables, the preferred table is dot exactly when the
CPU has it, and `tide-det` prints the outputs every x86 class prints (gate
M11). QEMU translates the instructions, so its timings say nothing about a
real core; NEON and dot throughput on an Arm machine are pending hardware.

SME (`arm_sme*`): SMOPA adds four byte products into each 32-bit element
of a ZA tile, so with the vectors predicated to 64 bytes one instruction
serves sixteen weight rows and sixteen activations, as the tile of AMX does,
and the same packed batch (`kernels::pack`) feeds it. Streaming mode
forbids the NEON code the compiler emits, so each run of products is one
assembly block between SMSTART and SMSTOP that writes its sums to memory;
the fold is the shared one, so the bits of SME prints dot. A streaming vector
shorter than 64 bytes leaves the class off. The host declares SME from
The hwcaps of Linux (HWCAP2_SME and SME_I8I32). Under QEMU 9.2 (`-cpu max`,
streaming vectors of 64 and 32 bytes) the proofs pass, the tile proof
running SME at 64 and leaving it off at 32, and `tide-det` on Qwen3-0.6B
(4 sessions, 24 tokens) prints outputs dcea91cd on sme as on every other
class, its receipts 84a14453 the same resident and streamed. QEMU 8.2.2, those of Ubuntu, writes
the 4-way the sums of outer product to the wrong tile elements, which a probe
against the reference shows and 9.2 corrects, so the SME runs here use a
9.2 built from source. Dot stays the preferred Arm class
(`kernels::best`) until a core with SME, such as the M4 of Apple, measures
where the tiles of SME pay; those numbers and the `tile_from` thresholds for
SME are pending hardware.

## Gate M3: a model larger than memory, a wave at a time

`tide::wave` reads the model a unit at a time (each layer, then the output
matrix in row chunks no larger than a layer), applies each unit to every
row of the wave, and reads the next unit while one computes. Memory holds
two units, the rows' hidden states and the caches. The proofs show a
streamed wave gives the resident forward the bits of the pass, reads every unit
exactly once, and never has more than two in flight. On a host the reader
(`tide_bench::direct`) uses O_DIRECT, so no byte comes from the page cache;
in NONOS the same trait is the DMA of the NVMe driver (gate M9).

Qwen3-32B Q4_K_M (`Qwen3-32B-Q4_K_M.gguf`, 19762149024 bytes, the pinned
SHA-256 `efd971561896866f0e910cce52761ca77b1b138090c7f15fe284676d57d1f689`)
on this host, which has 15 GiB of memory, 4 threads (`tide-wave`):

| | |
|---|---|
| Units per wave | 67 (64 layers, 3 output chunks), largest 295.1 MiB |
| Read per wave | 18424 MiB |
| Tokens of session 0 | 151667 198 32313 11 (`<think>`, newline, `Okay`, `,`) |

| Sessions | Decode wave | Tokens per wave | Tokens/s | Prefill wave | Peak memory |
|---|---|---|---|---|---|
| 1 | 18.6 s (mean of 3) | 1 | 0.05 | 60.8 s, 20 rows | 650 MiB |
| 8 | 17.2 s (mean of 2) | 8 | 0.46 | 95.2 s, 160 rows | 761 MiB |
| 32 | 15.7 s (mean of 2) | 32 | 2.03 | 301.8 s, 640 rows | 1199 MiB |

The model is a third larger than the memory of the machine and runs in 0.65 to
1.2 GiB. A decode wave is bound by the virtual disk (0.8 to 1.4 GB/s), so
its time does not grow with the sessions riding it: 32 sessions get 32
tokens from the read that gives one session one. The one-session row was
measured before the batched kernels below; the 8- and 32-session rows
with them.

The matrices of a wave meet many rows at once, so K-quant weights are unpacked
once per block and met by every row (`kernels::batch`), the rows taken 32
at a time so they stay in cache, and the terms of each row are added by the
same fold steps as those of a lone row: the proofs hold every class batched
kernel to the single-row bits for batches of 1 to 33. Prefill went from
3.0 s to 0.47 s per row on the 32B model.

How the cost of a wave is shared, Qwen3-0.6B streamed the same way, decode
waves only:

| Sessions | Seconds per wave | Tokens per wave | Tokens/s |
|---|---|---|---|
| 1 | 0.29 | 1 | 3.4 |
| 8 | 0.26 | 8 | 30.8 |
| 32 | 0.55 | 32 | 58.2 |

One read of the weights serves every session riding the wave: eight
sessions cost what one does, and 32 cost less than two.

## The engine

`engine::Engine` is the ABI semantics over one model: sessions with their
caches, one request each, `step` running one wave of every session with
work (all wave and interactive sessions, background ones while there is
room, in session order) and sampling at each position as the ABI
specifies, `poll`, `cancel`, and a receipt for each finished request. A
`Runner` decides where the weights are: `Resident` or `Streamed` through
the tide. The proofs show the receipt of a request is the same alone, beside
three other sessions, in a reused cache slot and through the tide, and
that every refusal the ABI page names happens.

Each second the service writes a record for each model to the NONOS
event log (NEVL kind `engine_stats`, 0x0401, from the engine source):
the share of the second spent in waves, tokens per second, the context
the sessions hold against what they could hold, the memory the weights
take, and the name of the model. `engine::stats` forms the body exactly as
abi/event_log.toml lays it out; framing and chaining the record are the
those of event log, and the host `log` hands it there.

## Gate M4: speculative waves

With a draft model attached, the draft of each session proposes up to K tokens
before the wave; the wave carries them as rows and samples the model at
each position; a proposal is kept while it equals the token of the model.
Because the draw of the sampler depends only on the seed and the position, the
tokens are exactly the ones the plain run makes: speculation changes the
number of waves, never the output. The proofs show it with a draft that
always agrees (the model itself) and one that rarely does (another
model). A draft must share the vocabulary of the model, id for id.

Qwen3-32B streamed as the model, Qwen3-0.6B Q8_0 resident as the draft,
4 sessions, greedy, 12 tokens each (`tide-spec`):

| K | Waves | Tokens per session per wave | Tokens/s | Proposals kept | Output digests |
|---|---|---|---|---|---|
| 0 | 11 | 1.00 | 0.37 | | 31e21d86 24b06fae 6b40b446 ac4d82da |
| 4 | 3 | 3.67 | 1.23 | 32 | 31e21d86 24b06fae 6b40b446 ac4d82da |

The draft adds about 1.5 s to a 10 to 12 s wave. The first tokens of a
reply are easy to guess, so the same four sessions also ran 48 tokens:

| K | Waves | Tokens per session per wave | Tokens/s | Proposals kept | Output digests |
|---|---|---|---|---|---|
| 0 | 47 | 1.00 | 0.31 | | 9e17b5c3 1b9adf4a d7d351ee 619bc43b |
| 4 | 16 | 2.94 | 0.82 | 128 | 9e17b5c3 1b9adf4a d7d351ee 619bc43b |

## Gate M5: shared prefixes and 4-bit caches

A shared prefix is run once (`Engine::put_prefix`, under the ABI prefix
id) and every session opened on it reads its positions from the cache of the prefix; a session holds only the positions after it. The proofs show a
session on a prefix makes exactly the tokens of a session that ran the
whole prompt itself, at every width, and that the engine cache bytes
count the prefix once.

A cache holds 16, 8 or 4 bits a value. 4-bit keys proved too lossy (58%
top-1 agreement with f16 as Q4_0, 47% as Q4_1), so a 4-bit cache keeps
its keys at 8 bits (Q8_0) and its values at 4 (Q4_0). Qwen3-0.6B, a
256-token prefix the model wrote itself, 8 sessions each asking its own
question for 32 greedy tokens (`tide-kv`); "top-1" is the share of
positions where the width top token is f16 when both read the f16
the tokens of run:

| Width | Bytes per position | Prefix | Per session | Top-1 as f16 |
|---|---|---|---|---|
| f16 | 114688 | 28672 KiB | 4144 KiB | 100.0% |
| 8 | 60928 | 15232 KiB | 2202 KiB | 96.5% |
| 4 (8-bit keys) | 46592 | 11648 KiB | 1684 KiB | 95.3% |

Agents per GiB follow from the bytes per position. Qwen3-32B keeps 64
layers of 8 KV heads of 128: 256 KiB a position at f16, 104 KiB at the
4-bit width. Each agent with 2048 positions of its own beside a shared
prefix: 2.0 agents per GiB at f16, 4.9 at the 4-bit width, the prefix
counted once however many share it. Hibernation (gate M8) moves idle
agents' caches to the drive, so only the agents riding a wave count.

## Gate M11: deterministic receipts

The tokens of a deterministic session depend only on the model, its input,
its seed and its sampling settings: every kernel class forms the same
bits (gate M2), the result of a row does not depend on its neighbours in a wave
or on the thread count, and the draw of the sampler depends only on the seed
and the position. The receipt names the CPU class it ran on and holds
nothing else that varies between machines.

Qwen3-0.6B Q8_0 (digest 9465e63a...), 4 sessions with seeds 1 to 4, 24
tokens each sampled at temperature 0.7, top-k 40, top-p 0.9 (`tide-det`);
"receipts" is SHA-256 over the four receipt digests, "outputs" over the
four output digests:

| Run | Receipts | Outputs |
|---|---|---|
| x86-64, AVX2, process 1 | 2c18889a0c5333d0 | dcea91cd748018a2 |
| x86-64, AVX2, process 2 | 2c18889a0c5333d0 | dcea91cd748018a2 |
| x86-64, AVX2, streamed through the tide | 2c18889a0c5333d0 | dcea91cd748018a2 |
| x86-64, AVX-512 VNNI, resident and streamed | e9817ea18a456eeb | dcea91cd748018a2 |
| x86-64, AVX-512BW | ea11ff8372bcaa13 | dcea91cd748018a2 |
| x86-64, scalar | 7b23be9cc0d098ef | dcea91cd748018a2 |
| aarch64 (QEMU user mode), scalar | 7b23be9cc0d098ef | dcea91cd748018a2 |
| aarch64 (QEMU user mode), NEON | 66754eccc0b38b68 | dcea91cd748018a2 |
| aarch64 (QEMU user mode), dot, resident and streamed | 296aea37dbfec21a | dcea91cd748018a2 |

Two processes of one class give identical receipts, resident or
streamed. Every class gives the same tokens, its receipts differing only
in the class they name; and the scalar class gives the same receipts on
aarch64 as on x86-64. What remains for a hardware run: two physical
machines of one class, which the design and these runs predict agree.

A receipt is checked by re-execution through its inference record (the
engine ABI `record`): the receipt whole, the kernel of the engine set
(`kernels::KERNEL_SET`), and the digests of the prompt of the request and of
the whole context, followed by the context and output tokens. Its digest
is BLAKE3 under the domain `NONOS.engine.inference.v1`, which the receipt
the build link lists of the chain; a bundle attaches the record. This is proof by
re-execution, not a zero-knowledge proof of inference. `replay` answers a
match or the index of the first output token that differs
(`first_divergence`, which the proofs hold to every pair of streams of up
to four tokens over two values), and refuses a record whose streams are
not the ones it names, one of a fast-mode request, and one of another
kernel set.

The jury run: `tide-det` on Qwen3-0.6B, 8 deterministic sessions of 24
tokens on the AVX2 class, wrote 8 records; `tide-replay`, a separate
process, re-ran them on other classes and reports the determinism rate,
the records that re-ran byte for byte out of those given:

| Jury | Determinism rate |
|---|---|
| x86-64, scalar | 8 of 8 |
| x86-64, AMX | 8 of 8 |
| x86-64, VNNI, streamed through the tide | 8 of 8 |
| aarch64 (QEMU 9.2 user mode), dot | 8 of 8 |

A record with one output token changed fails its stream check, and one
given the file of another model is refused for naming another model. The
proofs re-run records of the second request of a session, sampled, at the f16
and 4-bit widths, show a changed output diverges at the token it changed,
refuse fast-mode and other-kernel-set records, and read a record through
the bytes of the service. What remains: the same run with a jury that is a
second physical machine, on the booted image.

## Gate M8: agents as processes

A session that is not riding the waves can sleep: its cache is written to
a vault (a file per session on a host, a kernel object on the drive in
NONOS) with a SHA-256 over every byte, its memory is given back, and it
wakes with every byte as it was. `make_room` puts idle sessions to sleep,
the longest idle first, until the caches in memory fit a budget;
`wake_busy` wakes those given work. The proofs show a session that sleeps
mid-request, at any width and on a shared prefix, makes the tokens and
receipt it would have made awake, holds no cache while asleep, rides no
wave, and that a cut or changed image is refused.

Qwen3-0.6B resident, 1024 agents on a shared prefix at the 4-bit width,
each asking its own question for 8 tokens, 32 riding a wave, the caches
kept to what the agents of one wave need (`tide-agents`, vault on the
container disk):

| | |
|---|---|
| Agents alive | 1024 |
| Tokens made | 8192 in 190.4 s |
| Caches in memory | 18.8 MiB at the end, 37.9 MiB at most |
| Caches in the vault | 573.7 MiB, 961 agents asleep |
| One sleep | 2.53 ms on average, written and synced |
| One wake | 3.43 ms on average |
| Peak resident memory | 720 MiB, the 610 MiB model included |

Memory holds the agents riding a wave, not the agents alive: a thousand
agents cost the memory of the 32 at work.

## Gate M9: a chat beside the agents

Interactive sessions ride their own lane: a wave leaves them alone, and
the host runs the lane (`Engine::step_interactive`) from a hook the
resident runner calls after each layer and the tide after each unit, so a
chat never waits for a whole wave. A wave can also cap its rows
(`set_rows_per_wave`), writing a long prompt over several waves so no
layer runs long. The proofs show the lane makes the tokens a wave session
would, and that any row cap, with or without a draft, changes no receipt.

The host decides how much of the time the lane takes: after each layer
or unit, `tide-chat` runs chat tokens until the lane has used a SHARE of
the time since it last ran. Chat on Qwen3-0.6B, resident, asking 32
greedy tokens; 32 agents on Qwen3-0.6B asking 16 each, at most 64 rows a
wave:

| Share | Chat alone | Chat beside 32 agents | Agents alone | Agents beside the chat |
|---|---|---|---|---|
| one token a layer | 46 to 50 ms a token | 75 ms | 34.9 tok/s | 31.6 tok/s |
| 0.5 | | 48 ms | 34.8 tok/s | 31.3 tok/s |
| 1 | | 45 ms | 34.4 tok/s | 31.6 tok/s |

With half the lane time the chat runs beside 32 agents as fast as it
runs alone, and the agents keep 90% of their rate. With the agents on
Qwen3-32B streamed through the tide (32 agents asking 4 tokens each), a
unit takes half a second, so one chat token a unit is 560 ms a token
(agents 0.33 against 0.36 tokens/s). With half the lane time the chat
takes 92 ms a token, its first after 1.45 s, and the agents keep 89% of
their rate (0.31 against 0.35 tokens/s). The rest of the gap to the 50 ms
the chat takes alone is the four threads it shares with the agents'
kernels; NONOS, which owns the scheduler, can give the lane a core of its
own.

## Gate M6: mixtures of experts, read expert by expert

The layer of a mixture is read without its experts; the wave routes its rows,
then reads only the experts some row chose, while the next layer is read.
Routing follows llama.cpp for Qwen3: a softmax over every expert, the
most probable kept, their weights divided by their sum, each row experts
added in the order chosen. The proofs show a mixture layer equals its
experts added by hand, a batch equals its steps, and a streamed wave gives
the resident bits while reading only the routed experts.

Qwen3-30B-A3B Q4_K_M (`Qwen3-30B-A3B-Q4_K_M.gguf`, 18556685824 bytes, the
pinned SHA-256 `0d003f6662faee786ed5da3e31b29c978de5ae5d275c8794c606a7f3c01aa8f5`),
48 layers of 128 experts, 8 used, on this 15 GiB host (`tide-wave`):

| Sessions | Read per decode wave | Of the file | Wave | Tokens/s | Peak memory |
|---|---|---|---|---|---|
| 1 | 1831 MiB | 10.3% | 1.01 s | 0.99 | 1222 MiB |
| 8 | 2024 MiB | 11.4% | 1.46 s | 5.49 | 1381 MiB |
| 32 | 2100 MiB | 11.9% | 3.45 s | 9.28 | 1713 MiB |

The first 16 greedy tokens of the bench prompt are those of llama.cpp, token for
token (both digests f0806aea).

DeepSeek-Coder-V2-Lite-Instruct Q4_K_M (`deepseek2`, 10364416768 bytes,
SHA-256 `603bd3f8...`, checked): 27 layers, the first dense, the rest 64
experts with 6 used beside 2 shared ones; attention through a 512-wide
latent with 192-wide keys of which 64 turn and 128-wide values; YaRN
stretching 4096 trained positions 40 times. Its own template prompt
("User: Write a C function that reverses a string in place.\n\nAssistant:"),
128 greedy tokens, streamed through the tide on this host: Tide gives
the tokens of llama.cpp, all 128, which both its attention paths agree on.
Decode runs at 1.25 tokens/s streamed. The proofs build a tiny model of the
same shape (YaRN past its trained length, a dense layer, routed and shared
experts) and show a batch equals its steps and a streamed wave the resident
bits, and that its routing scales the softmax weights without
renormalizing them.

## Gate M7: fitted models

A profile counts the experts the waves of a machine choose; the most chosen,
up to a memory budget, are kept in memory (`ExpertCache`), and a row that
chooses another reads it through the tide. A fitted model so made
computes exactly what the full model does, so it passes every sealed test
the full model passes; receipts name it by a digest of the full model and
the experts kept (`Fitted::digest`, `Engine::set_fitted`). The proofs show
it gives the bits of the full model while reading less.

Qwen3-30B-A3B, a profile of 8 sessions asking 16 greedy tokens each, a
budget of 4096 MiB, then 8 other sessions with other prompts (`tide-fit`):

| | Experts in memory | Read per wave | Tokens/s | Outputs |
|---|---|---|---|---|
| Full model | 0 | 3201 MiB | 2.79 | ee33c16c |
| Fitted | 1403 of 6144, 3842 MiB | 1763 MiB | 3.76 | ee33c16c |

Pruning experts outright is smaller still, and no longer exact, so it is
accepted only through sealed tests. A pruned model is a file of its own
(`Gguf::without_experts`: each layer router rows and expert rows for the
experts it keeps, the rest whole, written as a header and ranges copied
from the full file), with a digest of its own for receipts to name. The
proofs show a model keeping every expert gives the logits of the full model,
and one keeping some holds exactly those experts' bytes.

`tide-prune` profiles a workload, keeps the K of each layer most chosen
experts, and runs a sealed set of other requests on the full and the pruned
model: every test must give the full model tokens, or the pruned model
is refused. DeepSeek-Coder-V2-Lite (64 experts a layer, 6 used), chat
requests in its own template, 16 greedy tokens each, streamed:

| Kept | File | Profiled on | Sealed tests passed | Verdict |
|---|---|---|---|---|
| 32 of 64 | 5.59 GB of 10.36 | 8 requests | 6 of 8 (one parts at token 2) | refused |
| 48 of 64 | 7.98 GB | 8 requests | 7 of 8 | refused |
| 56 of 64 | 9.17 GB | 16 requests | 12 of 16 (two part at token 2) | refused |

DeepSeek-V2 keeps the softmax weights without renormalizing them, so an
expert dropped from a token top six changes that token sum, and greedy
decoding follows. On this model the gate refuses every pruned form tried;
the fitted form above, which is exact, is the one that passes, and pruning
waits on a workload whose sealed tests a pruned model passes.
