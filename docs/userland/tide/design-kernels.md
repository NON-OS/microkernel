# Tide design: kernel classes, sampling, sessions and caches

The CPU kernel classes, sampling, a session that moves from one engine to another, and the caches; part of [Tide design](design.md).

## Kernel classes

| Class | ISA | Rows one at a time | the batch of a wave |
|---|---|---|---|
| `Scalar` | any | portable Rust | row by row ([`kernels/class.rs:32`](../../../userland/tide_engine/src/kernels/class.rs#L32 "CpuClass::Scalar")) |
| `X86V3` | AVX2, F16C | 256-bit byte products | AVX2 batch, blocks unpacked once ([`kernels/class.rs:34`](../../../userland/tide_engine/src/kernels/class.rs#L34 "CpuClass::X86V3")) |
| `X86Avx512` | AVX-512BW | 512-bit steps | AVX2 batch ([`kernels/class.rs:36`](../../../userland/tide_engine/src/kernels/class.rs#L36 "CpuClass::X86Avx512")) |
| `X86Vnni` | AVX-512 VNNI | VNNI for Q8_0 | K-quants: the AMX split sums by VNNI; Q8_0 vpdpbusd tiles ([`kernels/class.rs:38`](../../../userland/tide_engine/src/kernels/class.rs#L38 "CpuClass::X86Vnni")) |
| `X86Amx` | AMX-TILE, AMX-INT8 | VNNI and AVX-512BW rows | TDPBSSD tiles ([`kernels/class.rs:40`](../../../userland/tide_engine/src/kernels/class.rs#L40 "CpuClass::X86Amx")) |
| `ArmNeon` | NEON | widened byte products | row by row ([`kernels/class.rs:42`](../../../userland/tide_engine/src/kernels/class.rs#L42 "CpuClass::ArmNeon")) |
| `ArmDot` | SDOT | four byte products per lane | row by row ([`kernels/class.rs:42`](../../../userland/tide_engine/src/kernels/class.rs#L42 "CpuClass::ArmNeon")) |
| `ArmSme` | SME, SME_I8I32 | dot rows | SMOPA tiles ([`kernels/class.rs:42`](../../../userland/tide_engine/src/kernels/class.rs#L42 "CpuClass::ArmNeon")) |
| `Wasm128` | wasm simd128 | byte pairs by i32x4.dot_i16x8 | row by row ([`kernels/class.rs:46`](../../../userland/tide_engine/src/kernels/class.rs#L46 "CpuClass::Wasm128")) |

`kernels::best` takes the last class in `BUILT` the CPU and its OS run
([`kernels/class.rs:98`](../../../userland/tide_engine/src/kernels/class.rs#L98 "best")). AMX needs the grant of the OS of the tile state
([`kernels/class_x86.rs:40`](../../../userland/tide_engine/src/kernels/class_x86.rs#L40 "xcr0")); on a Linux host `tide_bench` asks for it
(`arch_prctl(ARCH_REQ_XCOMP_PERM)`, [`src/class.rs:75`](../../../userland/tide_bench/src/class.rs#L75 "ARCH_REQ_XCOMP_PERM")),
and the XCR0 the NØNOS kernel sets does not enable it, so there the class
stays off ([`validation/sse_avx.rs:67`](../../../src/arch/x86_64/boot/validation/sse_avx.rs#L67 "write_xcr0")).

On x86-64 the K-quant row kernels ask for every cache line of the block
twenty-four blocks ahead (`kernels::x86::ahead`, [`kernels/x86.rs:106`](../../../userland/tide_engine/src/kernels/x86.rs#L106 "AHEAD"), [`kernels/x86.rs:115`](../../../userland/tide_engine/src/kernels/x86.rs#L115 "ahead")). One thread
does not keep enough loads in flight to read at the rate of the memory on
its own.

The AMX kernels issue four tile products, each into its own sum tile,
before storing any (`kernels::x86_amx_pair`, [`kernels/x86_amx_pair.rs:17`](../../../userland/tide_engine/src/kernels/x86_amx_pair.rs#L17 "four")), so the unit does not wait on
a store it would read straight back.

Without AMX, the VNNI class forms the K-quants' block sums sixteen
activations to a register: the packed batch holds sixteen activations'
four bytes side by side, so one broadcast weight dword meets all of them
in one `vpdpbusd`. Each sub-block of a row is summed and then multiplied
by its scale, half the products of the tile unit hi and lo runs: Q4_K
nibbles as they are (`kernels::x86_vnni_k4`, [`kernels/x86_vnni_k4.rs:42`](../../../userland/tide_engine/src/kernels/x86_vnni_k4.rs#L42 "q4_k")), Q6_K values plus 32, the
32 taken back out from the activations' sub-block sums, which the packed
batch carries once (`kernels::tiles_sums`, `kernels::x86_vnni_q6`,
[`kernels/tiles_sums.rs:36`](../../../userland/tide_engine/src/kernels/tiles_sums.rs#L36 "sums_len"), [`kernels/x86_vnni_q6.rs:39`](../../../userland/tide_engine/src/kernels/x86_vnni_q6.rs#L39 "q6_k")). The
AMX kernels' fold and store follow unchanged.

## Sampling

`sample::sample` ranks candidates by logit, the lower id first among
equals, keeps `top_k`, weighs them by `exp((l - max) / T)`, cuts at
`top_p` of the total and draws with SplitMix64 keyed by the seed and the
absolute position. The draw depends on nothing else, so a speculative
wave, a hibernated session and a replay all draw the same tokens
([`sample/sampler.rs:90`](../../../userland/tide_engine/src/sample/sampler.rs#L90 "sample"), [`sample/mod.rs:22`](../../../userland/tide_engine/src/sample/mod.rs#L22 "splitmix64")).
Candidates whose weight is below 2^-24 cannot change a running sum that
starts at 1, so they are dropped before ranking ([`sample/sampler.rs:60`](../../../userland/tide_engine/src/sample/sampler.rs#L60 "weight")); a test holds the result
to the full ranking of the spec.

## A session that moves

`Engine::depart` takes a session out of an engine as an image and closes
it there; `Engine::arrive` opens it in another engine of the same model
([`engine/leave.rs:31`](../../../userland/tide_engine/src/engine/leave.rs#L31 "depart"), [`engine/depart.rs:34`](../../../userland/tide_engine/src/engine/depart.rs#L34 "arrive")). The image holds
the spec, every token of the context and the request as it stands
([`engine/moved.rs:18`](../../../userland/tide_engine/src/engine/moved.rs#L18 "cache")); the cache is not in it. The
tokens of a session depend on its context, its seed and the position
alone, so the engine it arrives in writes the cache again from the context
and goes on with the tokens the first would have made. The image names the
model by its SHA-256 and ends with the SHA-256 of all before it: one that
was changed or cut, or made on another model, opens nothing
([`engine/moved.rs:64`](../../../userland/tide_engine/src/engine/moved.rs#L64 "sum"), [`engine/moved_read.rs:39`](../../../userland/tide_engine/src/engine/moved_read.rs#L39 "take")). A session on a shared
prefix says how many tokens of its context are the prefix, and arrives on
it, the prefix run again first where it is not held
([`engine/arrive_on.rs:29`](../../../userland/tide_engine/src/engine/arrive_on.rs#L29 "arrive_on")). A session asleep moves without waking (`Engine::depart_from`,
[`engine/leave.rs:39`](../../../userland/tide_engine/src/engine/leave.rs#L39 "depart_from")), its cache taken out of the vault.

## Caches

A session KV cache holds 16, 8 or 4 bits a value (`kv`,
[`kv/format.rs:17`](../../../userland/tide_engine/src/kv/format.rs#L17 "bits")). The 4-bit width keeps
keys at 8 bits (Q8_0) and values at 4 (Q4_0): 4-bit keys agreed with the
top f16 token at 58% of positions, against 92.2% for this form
(`tide-kv`, [`docs/speculation.md:41`](../../../userland/tide_engine/docs/speculation.md#L41 "58%"),
[`docs/speculation.md:53`](../../../userland/tide_engine/docs/speculation.md#L53 "92.2%")). A shared prefix is run once; sessions on it
read its positions from its cache and hold only their own. A session that
ends can leave the head of its context as a prefix, its positions copied
and none run again, and a kept prefix gives a shorter head that reads the
positions where they are ([`engine/keep.rs:33`](../../../userland/tide_engine/src/engine/keep.rs#L33 "keep_prefix"), [`kv/head.rs:29`](../../../userland/tide_engine/src/kv/head.rs#L29 "head")). Positions many
caches read are counted once in the bytes the engine reports, and freed
when the last cache that reads them goes ([`kv/head.rs:58`](../../../userland/tide_engine/src/kv/head.rs#L58 "held")). A request read from a kept head
makes the tokens the whole prompt makes, at 16, 8 and 4 bits
([`tests/prefix_keep.rs:32`](../../../userland/tide_engine_proofs/src/tests/prefix_keep.rs#L32 "on")). A thousand
sessions on one kept prefix of 24 tokens each answer as their whole
prompt alone, and the engine holds the prefix once and each session only
its own positions
([`tests/thousand_agents.rs:34`](../../../userland/tide_engine_proofs/src/tests/thousand_agents.rs#L34 "AGENTS"),
[`tests/thousand_agents.rs:31`](../../../userland/tide_engine_proofs/src/tests/thousand_agents.rs#L31 "PROJECT")).
