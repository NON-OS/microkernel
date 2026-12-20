# Tide design: kernel classes, sampling, sessions and caches

The CPU kernel classes, sampling, a session that moves from one engine to another, and the caches; part of [Tide design](design.md).

## Kernel classes

| Class | ISA | Rows one at a time | the batch of a wave |
|---|---|---|---|
| `Scalar` | any | portable Rust | row by row |
| `X86V3` | AVX2, F16C | 256-bit byte products | AVX2 batch, blocks unpacked once |
| `X86Avx512` | AVX-512BW | 512-bit steps | AVX2 batch |
| `X86Vnni` | AVX-512 VNNI | VNNI for Q8_0 | K-quants: the AMX split sums by VNNI; Q8_0 vpdpbusd tiles |
| `X86Amx` | AMX-TILE, AMX-INT8 | VNNI and AVX-512BW rows | TDPBSSD tiles |
| `ArmNeon` | NEON | widened byte products | row by row |
| `ArmDot` | SDOT | four byte products per lane | row by row |
| `ArmSme` | SME, SME_I8I32 | dot rows | SMOPA tiles |
| `Wasm128` | wasm simd128 | byte pairs by i32x4.dot_i16x8 | row by row |

`kernels::best` takes the last class in `BUILT` the CPU and its OS run.
AMX needs the grant of the OS of the tile state; on a Linux host
`tide_bench` asks for it (`arch_prctl(ARCH_REQ_XCOMP_PERM)`), and the
The XCR0 of NØNOS kernel does not enable it, so there the class stays off.

On x86-64 the K-quant row kernels ask for every cache line of the block
twelve blocks ahead (`kernels::x86::ahead`). One thread does not keep
enough loads in flight to read at the rate of the memory on its own; without
the prefetch, Q4_K decoding spent 18% of its kernel time waiting on the
last load of a block (perf on the bench host).

The AMX kernels issue four tile products, each into its own sum tile,
before storing any (`kernels::x86_amx_four`), so the unit does not wait on
a store it would read straight back.

Without AMX, the VNNI class forms the K-quants' block sums sixteen
activations to a register: the packed batch holds sixteen activations'
four bytes side by side, so one broadcast weight dword meets all of them
in one `vpdpbusd`. Each sub-block of a row is summed and then multiplied
by its scale, half the products of the tile unit hi and lo runs: Q4_K
nibbles as they are (`kernels::x86_vnni_k4`), Q6_K values plus 32, the
32 taken back out from the activations' sub-block sums, which the packed
batch carries once (`kernels::tiles_sums`, `kernels::x86_vnni_q6`). The
AMX kernels' fold and store follow unchanged.

## Sampling

`sample::sample` ranks candidates by logit, the lower id first among
equals, keeps `top_k`, weighs them by `exp((l - max) / T)`, cuts at
`top_p` of the total and draws with SplitMix64 keyed by the seed and the
absolute position. The draw depends on nothing else, so a speculative
wave, a hibernated session and a replay all draw the same tokens.
Candidates whose weight is below 2^-24 cannot change a running sum that
starts at 1, so they are dropped before ranking; a test holds the result
to the full ranking of the spec.

## A session that moves

`Engine::depart` takes a session out of an engine as an image and closes
it there; `Engine::arrive` opens it in another engine of the same model
(`userland/tide_engine/src/engine/leave.rs`, `depart.rs`). The image holds
the spec, every token of the context and the request as it stands
(`userland/tide_engine/src/engine/moved.rs`); the cache is not in it. The
tokens of a session depend on its context, its seed and the position
alone, so the engine it arrives in writes the cache again from the context
and goes on with the tokens the first would have made. The image names the
model by its SHA-256 and ends with the SHA-256 of all before it: one that
was changed or cut, or made on another model, opens nothing
(`userland/tide_engine/src/engine/moved_read.rs`). A session on a shared
prefix says how many tokens of its context are the prefix, and arrives on
it, the prefix run again first where it is not held
(`userland/tide_engine/src/engine/arrive_on.rs`). A session asleep moves
without waking (`Engine::depart_from`), its cache taken out of the vault.
The spans a session copies drafts from stay on the machine that granted
them.

## Caches

A session KV cache holds 16, 8 or 4 bits a value (`kv`). The 4-bit
width keeps keys at 8 bits (Q8_0) and values at 4 (Q4_0): 4-bit keys
agreed with the top of f16 token at 58% of positions, against 95.3% for this
form (`tide-kv`, gate M5). A shared prefix is run once; sessions on it
read its positions from its cache and hold only their own. A session that
ends can leave the head of its context as a prefix, its positions copied
and none run again, and a kept prefix gives a shorter head that reads the
positions where they are (`engine/keep.rs`, `kv/head.rs`). Positions many
caches read are counted once in the bytes the engine reports, and freed
when the last cache that reads them goes. A request read from a kept head
makes the tokens the whole prompt makes, at 16, 8 and 4 bits
(`userland/tide_engine_proofs/src/tests/prefix_keep.rs`). A thousand
sessions on one kept prefix of 24 tokens each answer as their whole
prompt alone, and the engine holds the prefix once and each session only
its own positions
(`userland/tide_engine_proofs/src/tests/thousand_agents.rs`).
