# The engine ABI

The engine is Tide, the local inference service every agent asks for tokens.
It is one IPC service, `engine.tide`; the bytes of every call are pinned in
`abi/engine.toml` (version 1), written and read by `userland/tide_abi`, and
held to that file by `userland/tide_abi_proofs`. Nothing leaves the machine:
models, caches and receipts stay local.

## Frames

Every request and every reply is a 16-byte `frame_v1` and then the
body of the call. A reply echoes the op, sets `flags.reply`, and carries `status`: 0, or
a negative errno from `abi/syscalls.toml` `[errors]`, in which case it has
no body. A body that carries tokens ends in a `u32` array whose length a
count field before it gives; a frame whose length disagrees with its counts
is `EINVAL`. A frame is at most 1 MiB, the IPC message limit.

| Errno | When |
|---|---|
| `EINVAL` | Malformed frame, unknown enum value, a count that disagrees with the length |
| `ENOSYS` | An op this engine version does not know |
| `ENOENT` | No such model handle, session, prefix or request, or a session or request record another process opened |
| `EACCES` | A model digest the signed catalogue does not pin, or bytes that do not hash to it |
| `ENOMEM` | No room for the session cache even after hibernating idle ones |
| `EBUSY` | The session already has a request running |
| `ERANGE` | The request would run past the context of the model |
| `E2BIG` | More tokens than one frame can carry |
| `EIO` | The drive failed a read the tide needed |

## Models

`open_model` names a model by the SHA-256 the signed model catalogue pins,
and optionally a fitted model and an adapter by theirs. The engine maps the
model as a read-only kernel object, shared by every session on it: a second
agent on the same model adds only its own cache. `model_info_v1.streamed`
says the model is larger than the memory of the engine and rides the tide from
the SSD, a layer at a time. With `allow_fitted`, the engine may serve a
fitted model (a compact model of the experts and neurons the work of this machine
uses, with the full model as fallback) only if it passed the same sealed
tests as the full one; the receipt names whichever produced the tokens.
engine.tide serves a fitted mixture when the model is streamed. The file of a fitted
model is `tide.fitted.v1`, the SHA-256 of the full model, then per layer
a bitmap of the experts kept (expert e at bit e % 8 of byte e / 8), and
the fitted digest is SHA-256 of that file. Its length follows from the
shape of the model, so a host lays it on the disk plan beside the model
(`tide-fit` writes it) and engine.tide imports it as
`/tide-fitted-<digest in hex>` by digest and length, the kernel checking
the hash, and serves it if it is a fit of the model opened and its
experts fit the memory left. A fitted mixture gives the
bits of the full model, so it passes every test the full model passes. Any other request
is served the full model, and says why on the kernel log.

A model split across files (the gguf-split `-00001-of-0000N` parts) is named
by the digest of its first part, the part that holds the metadata of the model; the
engine opens the other parts the catalogue pins beside it, checks each
against its own digest, and reads them as one model.

## Sessions, prefixes and requests

A session is the context of one agent: its tokens and its KV cache, stored at
`kv_bits` per value. At 4 bits the values are 4-bit and the keys 8-bit,
since 4-bit keys change too many of the tokens of a model. Sessions are cheap
and many may exist; a few dozen are active per wave, and an idle one is
hibernated to the SSD as a kernel object and resumed exactly, by the
engine under memory pressure or by the agent with `hibernate` and
`resume`.

A session belongs to its opener. The engine records the pid the kernel names as
the sender of `open_session`, and answers `submit`, `poll`, `cancel`,
`hibernate`, `resume`, `close_session` and `record` for that session only
to that process, and so `depart`; any other gets `ENOENT`, the answer for a session that does
not exist, so trying ids learns nothing. Receipts name digests alone and
are for anyone to check. Before a session opens, the engine closes every
session whose opener has exited, so its cache is freed and a later process
the kernel gives the same pid finds none of them.

`put_prefix` processes a token prefix once and keeps its cache; sessions
opened on that prefix start from it without recomputing or copying it. Its
id is the SHA-256 of `"tide.prefix.v1"`, the model digest and the tokens.
`put_prefix` runs the prefix at the 4-bit width, the one agents run at;
the engine computes it at another width once, when the first session at
that width opens on it.

`submit` appends tokens to a session and asks for up to `max_new` more; one
request runs per session at a time. A token is sampled from the logits of a
token the request runs, so a request that asks for tokens with no input on a
session whose every token is cached is `EINVAL`
(`userland/tide_engine/src/engine/submit.rs`). `poll` hands back the tokens generated
so far and the state of the request: running, or finished by length, by a stop
token, by `cancel`, or by reaching the context limit.

`depart` closes a session of the caller and answers its image (spec, context
and request, closed by a SHA-256); `arrive` opens it as a session of the caller
on a model of the same digest, its request going on where it stood
(`userland/tide_engine/src/service/moving.rs`), the image four bytes to a word,
the padding zero (`EINVAL` if not). A session too long for the reply (`E2BIG`)
stays; one asleep moves unwoken, its cache taken from the vault, and one on a
prefix arrives on it, run again where not held (`userland/tide_engine_proofs/src/tests/service_move_asleep.rs`, `service_move_prefix.rs`).

## Waves

A wave is one pass of the layers of the model. Each layer is read once, from
memory or by direct NVMe DMA into a pinned buffer while the previous layer
computes, and applied to every waiting session hidden state; one wave is
one step for every session riding it. With a draft model the draft
of a session proposes `draft_k` tokens before the wave, and the wave checks them all, so
a session can advance up to `draft_k + 1` tokens per wave.

`put_source` gives a session a span of a file its agent was granted, as
tokens. When a session draft model proposes nothing, the engine looks up
the last three tokens of the context in its spans and, where they occur (the
longest match back to 32 tokens, the latest among equals), proposes up to
32 tokens that follow them. The wave keeps a proposal only while it is the
token the wave makes at that place, so the output and the receipt are the
same with or without spans; code an agent edits is mostly the file it was
given, and a run copied from it takes one wave. A session holds at most
`source_tokens_max` (2^20) span tokens; past that `put_source` answers
`E2BIG`, and a token past the vocabulary `EINVAL`.

| Priority | Served |
|---|---|
| `interactive` | Between waves, on its own, so a chat stays fast while agents ride the tide |
| `wave` | In every wave |
| `background` | In the slots wave sessions leave free |

## Sampling

Temperature and top-p are Q16 fixed point (65536 is 1.0) so a request means
the same on every machine; temperature 0 is greedy, ties going to the lower
token id. Otherwise the candidates are the `top_k` highest logits (all when
0), ordered by logit and then token id. Each gets the weight
`expf((logit - max) * 65536 / temperature_16)` in f32, `max` being the
logit of the first candidate; the candidates are kept up to and including the
first at which the running sum of weights reaches `top_p_16 / 65536` of
the whole sum. The draw for the token at absolute position `p` is
`u = (splitmix64(seed ^ splitmix64(p)) >> 40) / 2^24`, and the token is the
first kept candidate whose running sum exceeds `u` times the kept sum.
`splitmix64(x)` is the SplitMix64 output for state `x`: `z = x + 0x9E3779B97F4A7C15`,
`z = (z ^ z >> 30) * 0xBF58476D1CE4E5B9`, `z = (z ^ z >> 27) * 0x94D049BB133111EB`,
`z ^ z >> 31`, all wrapping on 64 bits.

Because the draw depends only on the seed and the position, a draft token
is accepted exactly when it equals the token the model would sample there:
speculation changes how many waves a request takes, never its tokens.

## Deterministic mode

A deterministic session tokens depend only on the models, the CPU class,
the session tokens, its seed and the sampling settings. The engine holds
that by computing every row with the kernel set of one CPU class whatever
the machine also offers, by fixed reduction orders that do not depend on
how many sessions share a wave (the kernels are batch-invariant), by fixed
wave slots in ascending session order, and by the sampler above. A fast
session may use any kernel the CPU has and makes no such promise.

## Receipts

`receipt` returns `receipt_v1` for a finished request. It names the model,
fitted model, adapter, draft and prefix by digest; the CPU class and engine
version; the seed and sampling settings; the SHA-256 of the whole
context of the session with the new input, prefix included, and of the tokens it produced; and `digest`, the
SHA-256 of the first 288 bytes. Nothing in it depends on time or on which
other sessions shared a wave, so in deterministic mode two runs on two
machines of one class give byte-identical receipts. The signed
statement of the machine carries these digests; the engine itself signs nothing.

## Inference records

`record` (op 13, added to version 1 with nothing before it changed) takes a
request id and returns the inference record of the request:
`inference_record_v1`, then the session whole context before the
output of the request (prefix included, `start_position + n_input` tokens) and
the output. The head holds the receipt of the request whole (the model, fitted
model and adapter digests, the seed, the sampling, the CPU class and the
digest of the output token stream), the kernel set of the engine, and the SHA-256s
of the prompt of the request itself (the last `n_input` tokens of the context) and of
the whole context. Its digest is BLAKE3 of the domain
`NONOS.engine.inference.v1` followed by the 408 bytes of the head; that digest
is what the build link of the receipt chain lists (link 3,
`abi/receipt_chain.md`), and a bundle attaches the record itself.

A record is proof by re-execution, not a zero-knowledge proof of
inference. A machine of the CPU class of the receipt, running an engine of the
same kernel set, checks it by running the context as one request of a
fresh deterministic session with the seed of the receipt, sampling and cache
width, for `n_output` tokens with no stop tokens, and comparing the output
token for token: the answer is a match, or the index of the first token
that differs. That holds because the result of a row is the same alone or in a
batch, and the draw of the sampler depends only on the seed and the position;
every class computes the same bits, so a record re-runs on any class. A
record of a fast-mode request is not checkable this way. The engine holds
the record of a request until the session next submit, and replies `ENOENT`
after that.

## Status

`status` returns `status_v1`: waves run, tokens produced, draft tokens
accepted, bytes streamed from the SSD, sessions alive, active and asleep,
models open, and resident and cache bytes. These are the counters the Tide
gates are measured with.

## Tiers

`[tiers_v1]` (added to version 1 with nothing before it changed) is the set
of models the engine serves on each machine class: 4 GB, 8 GB, 16 GB, 32 GB
and 64 GB. At start the engine reads the machine free memory and takes the
largest class whose `free_mib` it has: what a machine of the class has free
once the system is up, not its size (a 4096 MiB machine has 1831 MiB free
when engine.tide starts). Each class names its members by
their tier in the model set (`userland/tide_engine/MODELS.md`), the role
each plays, and whether it is held in memory or streamed through the tide
with a window of two of its largest units; it names how many agents it
serves and how many keep their caches resident, the rest sleeping on the
volume between turns.

| Class | Members | Agents (resident) |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B as every role, held | 4 (3) |
| 8 GB | Qwen2.5-Coder-7B coder held, R1-Distill-Qwen-7B planner streamed | 8 (3) |
| 16 GB | Qwen2.5-Coder-32B coder and R1-Distill-Llama-70B planner, both streamed | 32 (12) |
| 32 GB | the 32B coder held, the 70B planner and Qwen3-30B-A3B reviewer streamed | 64 (8) |
| 64 GB | the 32B coder and Qwen3-30B-A3B held, the 70B planner streamed | 128 (24) |

A class needs its held models whole, its streamed windows, `kv_mib` for each
resident agent, and `reserve_mib` for the rest of the system, and its
`free_mib` holds all of that, and the heap of the engine is sized to it. Below
the smallest class no set is chosen: a model a client opens is held only
within a heap of a quarter of what is free, and otherwise streamed. A class
forced on a machine without room for it is refused rather than paged, and a
streamed member whose two largest units do not fit its window is refused
when it is opened (`ENOMEM`).

## Agents

`[agents_v1]` (added to version 1 with nothing before it changed) is the set
of models the roles of the forge ask on each machine class when its user
names none (`userland/agent_forge/src/cli/shipped.rs`, held equal to the
file by `agents_tests.rs` in `userland/agent_forge_proofs`). A class is
chosen by the free memory at start against the `free_mib` of the tier of
its name, and a machine above the largest listed class takes that one.

| Class | Every role | A coder that repeats a failure moves to |
|---|---|---|
| 4 GB | Qwen2.5-Coder-1.5B | stays |
| 8 GB | Qwen2.5-Coder-7B | stays |
| 16 GB | Qwen2.5-Coder-7B | Qwen2.5-Coder-14B |

The forge holds one model in memory at a time, so a class needs its largest
model whole, `kv_mib` for one session and `reserve_mib`. `attempts` is the
most attempts a task gets when its user sets no limit.
