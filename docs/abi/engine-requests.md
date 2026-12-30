# The engine ABI: sessions, requests, waves and sampling

This page covers sessions, shared prefixes and requests, how the engine batches requests into waves, and sampling.

## Sessions, prefixes and requests

A session is the context of one agent: its tokens and its KV cache, stored at
`kv_bits` per value ([`abi/engine.toml:77-80`](../../abi/engine.toml#L77-L80 "kv_bits")). At 4 bits the values are 4-bit and the keys 8-bit,
since 4-bit keys change too many of the tokens of a model ([`userland/tide_engine/src/kv/format.rs:52-58`](../../userland/tide_engine/src/kv/format.rs#L52-L58 "keys")). Sessions are cheap
and many may exist; an idle one is
hibernated to the SSD as a kernel object and resumed exactly ([`userland/tide_engine/src/engine/hibernate.rs:16-19`](../../userland/tide_engine/src/engine/hibernate.rs#L16-L19 "vault")), by the
engine under memory pressure or by the agent with `hibernate` and
`resume` ([`userland/tide_engine/src/engine/hibernate.rs:111-122`](../../userland/tide_engine/src/engine/hibernate.rs#L111-L122 "idle")).

A session belongs to its opener. The engine records the pid the kernel names as
the sender of `open_session`, and answers `submit`, `poll`, `cancel`,
`hibernate`, `resume`, `close_session` and `record` for that session only
to that process, and so `depart`; any other gets `ENOENT`, the answer for a session that does
not exist, so trying ids learns nothing ([`userland/tide_engine/src/service/table.rs:115-123`](../../userland/tide_engine/src/service/table.rs#L115-L123 "named")). Receipts name digests alone and
are for anyone to check. Before a session opens and before each wave, the engine closes every
session whose opener has exited, so its cache is freed, a request left running by a process that
was stopped makes no more tokens, and a later process
the kernel gives the same pid finds none of them ([`userland/tide_engine/src/service/sessions.rs:91`](../../userland/tide_engine/src/service/sessions.rs#L91 "reap_sessions"), [`userland/tide_engine/src/service/waves.rs:35`](../../userland/tide_engine/src/service/waves.rs#L35 "self.reap(host)")).
A model is that of the process that opened it: only that process closes it, any other gets
`ENOENT` ([`userland/tide_engine/src/service/models.rs:64`](../../userland/tide_engine/src/service/models.rs#L64 "m.owner == caller")).
Only that process uses it, too: `open_session` on it or with it as the draft, `put_prefix`,
`tokenize`, `detokenize`, `replay` and `arrive` from any other get `ENOENT`, the answer for a
model that is not open, so trying handles learns nothing and nothing is opened or run on the
model of another ([`userland/tide_engine/src/service/table.rs:106-113`](../../userland/tide_engine/src/service/table.rs#L106-L113 "model_of")). Before a model opens and before each wave,
the engine also closes each model whose opener has exited and that no session and no other model
uses, so a program stopped before it closed its model leaves no copy of it behind
([`userland/tide_engine/src/service/sessions.rs:69-73`](../../userland/tide_engine/src/service/sessions.rs#L69-L73 "unused"), [`userland/tide_engine/src/service/models.rs:40`](../../userland/tide_engine/src/service/models.rs#L40 "self.reap(host)")).

`put_prefix` processes a token prefix once and keeps its cache; sessions
opened on that prefix start from it without recomputing or copying it ([`userland/tide_engine/src/engine/prefix.rs:16-17`](../../userland/tide_engine/src/engine/prefix.rs#L16-L17 "cache kept")). Its
id is the SHA-256 of `"tide.prefix.v1"`, the model digest and the tokens ([`abi/engine.toml:163`](../../abi/engine.toml#L163 "tide.prefix.v1")).
`put_prefix` runs the prefix at the 4-bit width, the one agents run at ([`userland/tide_engine/src/service/models.rs:77-91`](../../userland/tide_engine/src/service/models.rs#L77-L91 "Q4"));
the engine computes it at another width once, when the first session at
that width opens on it ([`userland/tide_engine/src/service/sessions.rs:55-59`](../../userland/tide_engine/src/service/sessions.rs#L55-L59 "another width")).

`submit` appends tokens to a session and asks for up to `max_new` more ([`abi/engine.toml:185`](../../abi/engine.toml#L185 "max_new")); one
request runs per session at a time ([`userland/tide_engine/src/engine/submit.rs:41-42`](../../userland/tide_engine/src/engine/submit.rs#L41-L42 "EBUSY")). A token is sampled from the logits of a
token the request runs, so a request that asks for tokens with no input on a
session whose every token is cached is `EINVAL`
([`userland/tide_engine/src/engine/submit.rs:44`](../../userland/tide_engine/src/engine/submit.rs#L44 "sampled")). `poll` hands back the tokens generated
so far and the state of the request: running, or finished by length, by a stop
token, by `cancel`, by reaching the context limit, or for want of room: a wave of the
request the heap could not hold, its session left with the context it held ([`abi/engine.toml:243-251`](../../abi/engine.toml#L243-L251 "tokens_v1.state")).

`depart` closes a session of the caller and answers its image (spec, context
and request, closed by a SHA-256; [`userland/tide_engine/src/engine/moved_read.rs:63`](../../userland/tide_engine/src/engine/moved_read.rs#L63 "sum")); `arrive` opens it as a session of the caller
on a model of the same digest, its request going on where it stood
([`userland/tide_engine/src/service/moving.rs:17-24`](../../userland/tide_engine/src/service/moving.rs#L17-L24 "depart")), the image four bytes to a word,
the padding zero (`EINVAL` if not; [`userland/tide_engine/src/service/moving.rs:69-71`](../../userland/tide_engine/src/service/moving.rs#L69-L71 "EINVAL")). A session too long for the reply (`E2BIG`)
stays; one asleep moves unwoken, its cache taken from the vault, and one on a
prefix arrives on it, run again where not held ([`userland/tide_engine_proofs/src/tests/service_move_asleep.rs:29`](../../userland/tide_engine_proofs/src/tests/service_move_asleep.rs#L29 "a_session_asleep"), [`userland/tide_engine_proofs/src/tests/service_move_prefix.rs:78`](../../userland/tide_engine_proofs/src/tests/service_move_prefix.rs#L78 "a_session_on_a_prefix")).

## Text and tokens

The engine speaks tokens, so an agent that holds none of the files of a
model has it read text for it: `tokenize` takes UTF-8 text packed four bytes
to a `u32` word and answers the tokens of the open model, and with `chat` 1
the text as one user turn of its chat template up to the turn of the
assistant, with the tokens that end that turn ([`abi/engine.toml:207-218`](../../abi/engine.toml#L207-L218 "text_v1")); `detokenize` answers the bytes of tokens, special tokens left out
([`abi/engine.toml:222-225`](../../abi/engine.toml#L222-L225 "ids_v1")). The service answers ENOENT for a handle that names no open model and
E2BIG past 256 KiB of text or 64 Ki tokens ([`userland/tide_engine/src/service/text.rs:36-56`](../../userland/tide_engine/src/service/text.rs#L36-L56 "tokenize")). The
vocabulary is that the host read from the file of the model; a host that reads none answers ENOSYS
([`userland/tide_engine/src/service/host.rs:61`](../../userland/tide_engine/src/service/host.rs#L61 "tokenize")), as a release build of engine.tide does: only the development set,
which the agents run on, reads it ([`userland/capsule_tide/src/host/serve.rs:84`](../../userland/capsule_tide/src/host/serve.rs#L84 "tokenize")).

## Waves

A wave is one pass of the layers of the model. Each layer is read once, from
memory or by direct NVMe DMA while the engine computes, never through a page cache
([`userland/tide_engine/src/tide/prefetch.rs:16-18`](../../userland/tide_engine/src/tide/prefetch.rs#L16-L18 "NVMe")), and applied to the rows of every session riding the wave; one wave is
one step for every session riding it ([`userland/tide_engine/src/tide/wave.rs:16-17`](../../userland/tide_engine/src/tide/wave.rs#L16-L17 "One wave")). With a draft model the draft
of a session proposes `draft_k` tokens before the wave, at most `draft_k_max` (16; [`abi/engine.toml:12`](../../abi/engine.toml#L12 "draft_k_max")), and the wave checks them all, so
a session can advance up to `draft_k + 1` tokens per wave ([`userland/tide_engine/src/engine/wave_plan.rs:94-99`](../../userland/tide_engine/src/engine/wave_plan.rs#L94-L99 "proposed")).

`put_source` gives a session a span of a file its agent was granted, as
tokens ([`abi/engine.toml:123-128`](../../abi/engine.toml#L123-L128 "put_source")). When the draft model of a session proposes nothing, the engine looks up
the last three tokens of the context in its spans and, where they occur (the
longest match back to 32 tokens, the latest among equals), proposes up to
32 tokens that follow them ([`userland/tide_engine/src/engine/copy.rs:97-107`](../../userland/tide_engine/src/engine/copy.rs#L97-L107 "propose_copies"), [`userland/tide_engine/src/engine/copy.rs:30-33`](../../userland/tide_engine/src/engine/copy.rs#L30-L33 "KEY")). The wave keeps a proposal only while it is the
token the wave makes at that place, so the output and the receipt are the
same with or without spans; code an agent edits is mostly the file it was
given, and a run copied from it takes one wave ([`userland/tide_engine/src/engine/copy.rs:17-22`](../../userland/tide_engine/src/engine/copy.rs#L17-L22 "put_source")). A session holds at most
`source_tokens_max` (2^20) span tokens ([`abi/engine.toml:13`](../../abi/engine.toml#L13 "source_tokens_max")); past that `put_source` answers
`E2BIG`, and a token past the vocabulary `EINVAL` ([`userland/tide_engine/src/engine/copy.rs:48-51`](../../userland/tide_engine/src/engine/copy.rs#L48-L51 "E2BIG"), [`userland/tide_engine/src/engine/copy.rs:88-90`](../../userland/tide_engine/src/engine/copy.rs#L88-L90 "n_vocab")).

| Priority | Served |
|---|---|
| `interactive` | Between waves, on its own, so a chat stays fast while agents ride the tide ([`userland/tide_engine/src/service/waves.rs:16-17`](../../userland/tide_engine/src/service/waves.rs#L16-L17 "interactive")) |
| `wave` | In every wave |
| `background` | In the slots wave sessions leave free ([`userland/tide_engine/src/engine/wave_plan.rs:45-50`](../../userland/tide_engine/src/engine/wave_plan.rs#L45-L50 "Background")) |

The values are those of `[priority]` ([`abi/engine.toml:51-57`](../../abi/engine.toml#L51-L57 "Interactive")).

## Sampling

Temperature and top-p are Q16 fixed point (65536 is 1.0) so a request means
the same on every machine ([`abi/engine.toml:187`](../../abi/engine.toml#L187 "request means")); temperature 0 is greedy, ties going to the lower
token id ([`userland/tide_engine/src/sample/sampler.rs:41-50`](../../userland/tide_engine/src/sample/sampler.rs#L41-L50 "argmax")). Otherwise the candidates are the `top_k` highest logits (all when
0), ordered by logit and then token id. Each gets the weight
`expf((logit - max) * 65536 / temperature_16)` in f32, `max` being the
logit of the first candidate ([`userland/tide_engine/src/sample/sampler.rs:52-87`](../../userland/tide_engine/src/sample/sampler.rs#L52-L87 "weighed")); the candidates are kept up to and including the
first at which the running sum of weights reaches `top_p_16 / 65536` of
the whole sum. The draw for the token at absolute position `p` is
`u = (splitmix64(seed ^ splitmix64(p)) >> 40) / 2^24`, and the token is the
first kept candidate whose running sum exceeds `u` times the kept sum ([`userland/tide_engine/src/sample/sampler.rs:90-118`](../../userland/tide_engine/src/sample/sampler.rs#L90-L118 "sample")).
`splitmix64(x)` is the SplitMix64 output for state `x`: `z = x + 0x9E3779B97F4A7C15`,
`z = (z ^ z >> 30) * 0xBF58476D1CE4E5B9`, `z = (z ^ z >> 27) * 0x94D049BB133111EB`,
`z ^ z >> 31`, all wrapping on 64 bits ([`userland/tide_engine/src/sample/splitmix.rs:20-25`](../../userland/tide_engine/src/sample/splitmix.rs#L20-L25 "splitmix64"), [`userland/tide_engine/src/sample/splitmix.rs:29-31`](../../userland/tide_engine/src/sample/splitmix.rs#L29-L31 "draw")).

Because the draw depends only on the seed and the position, a draft token
is accepted exactly when it equals the token the model would sample there:
speculation changes how many waves a request takes, never its tokens.
