# tide_engine: gates M4 and M5

Speculative waves, then shared prefixes and caches at 4 bits a value.

## Gate M4: speculative waves

With a draft model attached, the draft of each session proposes up to K tokens
before the wave; the wave carries them as rows and samples the model at
each position; a proposal is kept while it equals the token of the model.
Because the draw of the sampler depends only on the seed and the position, the
tokens are exactly the ones the plain run makes: speculation changes the
number of waves, never the output. The proofs show it with a draft that
always agrees (the model itself) and one that rarely does (another
model). A draft must share the vocabulary of the model, id for id.

Qwen3-30B-A3B Q4_K_M streamed as the model, Qwen3-0.6B Q8_0 resident as
the draft (one vocabulary, id for id), 4 sessions, greedy, 12 tokens each
(`tide-spec MODEL DRAFT 4 12 K`, AMX class, 4 threads):

| K | Waves | Tokens per session per wave | Proposals kept | Output digests |
|---|---|---|---|---|
| 0 | 11 | 1.00 | 0 | 31e21d86 24b06fae 6b40b446 ac4d82da |
| 4 | 3 | 3.67 | 32 | 31e21d86 24b06fae 6b40b446 ac4d82da |

The first tokens of a reply are easy to guess, so the same four sessions
also ran 48 tokens:

| K | Waves | Tokens per session per wave | Proposals kept | Output digests | Tokens per second |
|---|---|---|---|---|---|
| 0 | 47 | 1.00 | 0 | d7ed284c ac83d4e3 82695c77 619bc43b | 1.83 |
| 4 | 16 | 2.94 | 130 | d7ed284c ac83d4e3 82695c77 619bc43b | 2.54 |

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
question for 32 greedy tokens (`tide-kv`, bench host); "top-1" is the
share of positions where the width top token is f16 when both read
the tokens of the f16 run:

| Width | Bytes per position | Prefix | Per session | Top-1 as f16 |
|---|---|---|---|---|
| f16 | 114688 | 28672 KiB | 4144 KiB | 100.0% |
| 8 | 60928 | 15232 KiB | 2202 KiB | 94.1% |
| 4 (8-bit keys) | 46592 | 11648 KiB | 1684 KiB | 92.2% |

Agents per GiB follow from the bytes per position. Qwen3-32B keeps 64
layers of 8 KV heads of 128: 256 KiB a position at f16, 104 KiB at the
4-bit width. Each agent with 2048 positions of its own beside a shared
prefix: 2.0 agents per GiB at f16, 4.9 at the 4-bit width, the prefix
counted once however many share it. Hibernation (gate M8) moves idle
agents' caches to the drive, so only the agents riding a wave count.
