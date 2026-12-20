# The engine ABI: sessions, requests, waves and sampling

This page covers sessions, shared prefixes and requests, how the engine batches requests into waves, and sampling.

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
