# tide_engine: gate M2, kernels per CPU class

The hot loops for each CPU class, and why every class computes the same bits as the scalar one.

## Gate M2: kernels per CPU class

Every class computes the same bits as the scalar one, by construction: a
SIMD kernel forms the integer sum of each block exactly (no 16-bit step can
saturate: a weight is at most 128 in magnitude and an activation 127) and
hands it to the float steps in `kernels::fold`, which every class expands
from one definition. f16 is widened by F16C, which is exact. The proofs run
every class this CPU has against scalar on rows with every kind of tail and
on the most extreme weights, and the rows of the tiny model equal scalar on
each class; on the real model the four classes print the same 64 tokens.

`tide-kernels` times the kernels of each class, one row at a time and against
a wave of 128 activations. `kernels::best` prefers AVX2 for x86 rows one
at a time, with the 512-bit classes for sessions that name them, and AMX
where it is granted, the order the runs of the bench host give; each class
decode and prefill against llama.cpp are in
[docs/userland/tide/measured.md](../../../docs/userland/tide/measured.md).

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
The XCR0 of the NONOS kernel holds x87, SSE, AVX and, on a CPU with it, AVX-512 state, never
the tile state (`src/arch/x86_64/boot/validation/sse_avx.rs`), so there the class stays
unavailable whatever a host declares.
Tiles pay from 4 activations for Q8_0 and from 16 for the K-quants, which
unpack first (`kernels::tile_from`, thresholds from the bench host
runs); below that, and for one row at a time, the class runs AVX2
kernels. On the bench host, Qwen3-0.6B Q8_0 with a 256-token prompt
prints the same tokens on avx2, amx and scalar, and the split
Qwen2.5-Coder-7B Q4_K_M with a 128-token prompt the same on avx2 and amx.
`tide-det` on the coder, 8 deterministic sessions of 16 tokens: all
outputs f2183e1f on avx2 and on amx.

On AArch64 two tables: NEON (byte products widened to 16 bits and added in
pairs) and dot (SDOT, four byte products into each 32-bit lane), with f16
widened by FCVTL, which is exact. NEON is in every AArch64 build; whether
the CPU has SDOT is in a system register user code may not read on every
OS, so the host declares it (`kernels::declare`) from what its OS reports:
The hwcaps of Linux on a host, the CPU record of the kernel in NONOS. Under QEMU user
mode (`-cpu max`, which has SDOT, and `-cpu cortex-a53`, which lacks it)
the proofs pass on both tables, the preferred table is dot exactly when the
CPU has it, and `tide-det` prints the outputs every x86 class prints (gate
M11). QEMU translates the instructions, so it says nothing of a real
core speed, and this page gives no NEON or dot speed.

SME (`arm_sme*`): SMOPA adds four byte products into each 32-bit element
of a ZA tile, so with the vectors predicated to 64 bytes one instruction
serves sixteen weight rows and sixteen activations, as the tile of AMX does,
and the same packed batch (`kernels::pack`) feeds it. Streaming mode
forbids the NEON code the compiler emits, so each run of products is one
assembly block between SMSTART and SMSTOP that writes its sums to memory;
the fold is the shared one, so the bits of SME prints dot. A streaming vector
shorter than 64 bytes leaves the class off. The host declares SME from
The hwcaps of Linux (HWCAP2_SME and SME_I8I32). The SME runs need QEMU 9.2
or later with `-cpu max,sme=on,sme-default-vector-length=64`, since a
shorter default streaming vector leaves the class off. Under QEMU 11.1.2
user mode at `6d890d8c46` the proofs pass 157 of 157 with SME on, every
SME product matching the bits of the scalar class, and the tile proof leaves
SME off at a 32-byte vector. QEMU 8.2.2, those of Ubuntu, writes the 4-way the sums of outer product to the wrong
tile elements, which a probe against the reference shows. Dot is the
preferred Arm class (`kernels::best`); SME speed and its `tile_from`
thresholds are a real core to give, and this page gives neither.
