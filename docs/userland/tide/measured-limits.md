# Tide measured: machine limits, the drive and a DeepSeek-V3 shaped file

Each kernel rate against the limit its work meets, weights streamed from the drive, and a DeepSeek-V3 shaped file run end to end; part of [Tide: measured against llama.cpp](measured.md).

## Against the machine limits

Each kernel rate as a share of the limit its work meets, on the same
machine, every figure the best of four runs. The tile kernels of Prefill meet
the core byte multiplier: `tide-peak` runs each class multiplier back
to back with no dependence between results (vpmaddubsw for avx2 and
avx512, vpdpbusd for vnni, tdpbusd for amx) on one core at 2.9 GHz
([`bin/tide_peak.rs:24`](../../../userland/tide_bench/src/bin/tide_peak.rs#L24 "peak")), and `tide-kernels` runs the kernel on one thread
against 128 activations, a 1024 x 3072 matrix in cache
([`bin/tide_kernels.rs:29`](../../../userland/tide_bench/src/bin/tide_kernels.rs#L29 "COLS"), [`bin/tide_kernels.rs:30`](../../../userland/tide_bench/src/bin/tide_kernels.rs#L30 "ROWS")). Decode one-row kernels meet memory:
`tide-roofline` reads a 512 MiB buffer on 4 threads (a stream test, best
49.6 GB/s) and runs each kernel over 512 MiB of weights on 4 threads
([`bin/tide_roofline.rs:68`](../../../userland/tide_bench/src/bin/tide_roofline.rs#L68 "512")).

Billions of byte products a second, and the share of the limit of the class
(row B-5 of [`0.9.4/ai.md:26`](../../release/0.9.4/ai.md#L26 "B-5")):

| Class | Limit | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|---|
| avx2 | 188.6 (64 a cycle) | 37.8 (20%) | 76.5 (41%) | 70.8 (38%) |
| avx512 | 367.7 (128 a cycle) | 38.3 (10%) | 104.6 (28%) | 94.4 (26%) |
| vnni | 368.8 (128 a cycle) | 91.0 (25%) | 155.3 (42%) | 114.9 (31%) |
| amx | 2242.0 (1024 a cycle at the clock of the unit) | 83.8 (4%) | 185.4 (8%) | 201.6 (9%) |

On the AMD Ryzen 9 7900 build machine, main at
b9172c96effecb075ab9458250cdeabcf15d3921, `taskset -c 3 tide-peak` and
`taskset -c 3 tide-kernels` five times each, interleaved (tide-peak
sha256 f7068c68aa162b756782c78e5c8600ceaab21e0eb508d599f1ed3bd586779cc1,
tide-kernels sha256 df7f3c4084bda997c08c361d7e75ec9facd157a5fab0629388f882c2846cfdfc,
log sha256 0389646bfcf648d3fcf551088050539b54c84b37cfdc683f0fe2903c7b896adf,
audit work at nice 19 taking about 33% of the CPUs): every class
multiplier runs at 313 to 316 G products a second at 4.87 to 4.92 GHz,
64 a cycle, AVX-512 and VNNI no wider than AVX2 on this core; the vnni
tiles against 128 activations reach 93.0 to 97.0 G (30%) on Q8_0, 154.8
to 157.1 G (49%) on Q4_K and 121.8 to 126.3 G (40%) on Q6_K.

Decode, GB/s of weights read, and the share of 49.6 GB/s
([`0.9.4-what-is-new/tide.md:93`](../../release/0.9.4-what-is-new/tide.md#L93 "49.6")):

| Class | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|
| avx2 | 40.7 (82%) | 36.1 (73%) | 38.1 (77%) |
| avx512 | 43.3 (87%) | 39.9 (80%) | 44.3 (89%) |
| vnni | 42.0 (85%) | 39.0 (79%) | 44.5 (90%) |
| amx | 45.7 (92%) | 41.4 (83%) | 43.7 (88%) |

On the AMD Ryzen 9 7900 build machine (12 cores, 24 threads, 93 GiB,
on the host), main at 9706b5d19bd8ea4c6e889568234ae2f9524bf239, binary
sha256 0386f561f50dfb8791650cc3d8220c46439d4672c989e99be3554e4ef9bd802b,
`taskset -c 2-5,14-17 tide-roofline 512` three times and
`taskset -c 0-7 tide-roofline 512` once, 8 threads, with audit work at
nice 19 taking about 32% of the CPUs. The vnni class Tide runs there read
Q8_0 at 79.4% to 81.4% of memory on CPUs 2-5,14-17 and 94.3% on 0-7,
Q4_K at 88.8% to 91.0% and 90.4%, Q6_K at 82.4% to 100.6% and 103.3%;
three of the four runs printed `Roofline 80: passed on X86Vnni`, the
third `Roofline 80: under 80% on X86Vnni: vnni Q8_0 79.4%`. The logs
have sha256 1e7609fcbc12b36c646eda68bb3183d980b8ecff4c789241770b8c151df4f8d2,
0b4f821037631a7c33ca6c671b3fdb797c8a022442ca3f6406fea2876dda9620,
8fef7285e0f30e04c8f965007133713661a80d61761b00973701f4d8542a5110 and
c892b80aaf830608bbef26aab4c970ff69860ef6d627f1a824ef4e43656cfa64. Shares
past 100% show the stream test itself moves with the load, so these
figures are a share under load, not a speed.

The three largest gaps, and what closes each:

- The AMX tile kernels reach 8% to 9% of the unit. Each block of 256
  values folds in f32 with its own activation scale, in block order, so
  its integer sums leave the tiles every block, and the vector fold takes
  about as long as the sixteen tdpbssd of the block
  ([`kernels/x86_amx_split.rs:84`](../../../userland/tide_engine/src/kernels/x86_amx_split.rs#L84 "tdpbssd")). Sum tiles kept across blocks would
  change the bits. A cheaper fold closes it.
- Q8_0 tiles reach 10% to 20% on avx2 and avx512: the weights are
  signed, so each step takes the signs onto the activation (vpsignb)
  before vpmaddubsw and widens every step to i32, three instructions for
  what vpdpbusd does in one ([`kernels/x86_avx2_tile_q8.rs:81`](../../../userland/tide_engine/src/kernels/x86_avx2_tile_q8.rs#L81 "_mm256_sign_epi8")). vnni runs the activations offset by 128
  through vpdpbusd, 25%; the rest there is the fold, a multiply and an
  add for each row and activation every 32 values
  ([`kernels/x86_vnni_q8.rs:18`](../../../userland/tide_engine/src/kernels/x86_vnni_q8.rs#L18 "128")).
- The avx512 tile passes reach 26% to 28% of the multiplier, against 42%
  for vnni: vpmaddubsw and vpmaddwd take two multiplies for each byte
  product vpdpbusd makes in one, and Q6_K repacks its sixteen rows a
  block on every call. A CPU with VNNI runs the vnni class; without it the
  two multiplies are the limit of the ISA, and a pack kept between calls,
  at the cost of its memory, removes the repack
  ([`kernels/x86_avx512_tile_pack.rs:39`](../../../userland/tide_engine/src/kernels/x86_avx512_tile_pack.rs#L39 "sixteen")).

The decode row kernels prefetch ahead of the row they read: the K-quant
ones 24 blocks ahead, measured against 12 and 36
([`kernels/x86.rs:106`](../../../userland/tide_engine/src/kernels/x86.rs#L106 "AHEAD"), [`kernels/x86.rs:104`](../../../userland/tide_engine/src/kernels/x86.rs#L104 "twelve")).

## Streaming from the drive (B-7)

B-7 asks Tide to stream weights at 90% of the rated sequential read of the
drive they sit on ([`0.9.4/ai.md:28`](../../release/0.9.4/ai.md#L28 "B-7")). Two runs on the same host and file give the two sides.
The rate Tide reads while it decodes a model streamed, nothing held:

    cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-run -- MODEL TOKENS 64 THREADS best streamed

`tide-run` reads the model with O_DIRECT
([`userland/tide_bench/src/direct.rs:34`](../../../userland/tide_bench/src/direct.rs#L34 "O_DIRECT")) and ends its keeping line
with the GB/s it read over the run. What the
drive itself reads, and which drive it is:

    cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-drive -- MODEL 8

`tide-drive` reads the whole file with O_DIRECT in 8 MiB spans, eight at a
time, and names the block device and its model from sysfs, whose data sheet
gives the rated read ([`bin/tide_drive.rs:32`](../../../userland/tide_bench/src/bin/tide_drive.rs#L32 "SPAN"), [`bin/tide_drive.rs:34`](../../../userland/tide_bench/src/bin/tide_drive.rs#L34 "sysfs")). A virtio disk in a KVM guest names no model and its
rate is that of the host, so B-7 is measured on a machine with the NVMe drive
itself. A run on a RAID1 pair of NVMe drives is recorded in row B-7
([`0.9.4/ai.md:28`](../../release/0.9.4/ai.md#L28 "B-7")).

Each drive of the pair, read through the mirror, from the sectors-read
counter of its member partition (field 3 of
`/sys/class/block/<part>/stat`) before and after a run, over its wall
time. On the AMD Ryzen 9 7900 build machine (12 cores, 24 threads,
93 GiB, on the host), md0 a RAID1 of two Micron_7450_MTFDKCB960TFR,
firmware E2MU200, main at 2e0ab32bbc7294fa7fc1dbb8a57f3791c58b09e4,
tide-run sha256 b3278b612d38c6788a8ca41ffdd634b501a447e14af90fb5c354b133e486165d,
three runs of `taskset -c 2-5,14-17 tide-run <coder-14b part 1>
100,200,300,400 33 8 vnni streamed depth=8 reach=2`, the page cache
dropped before each, audit work at nice 19 taking 31.8% of the CPUs:
each drive served half the reads, 6,050 and 6,052 MB/s, 6,077 and
6,066, 6,087 and 6,085, the run line ending `12.16 GB/s over the run`,
`12.20` and `12.23`, the reader keeping 7.6 to 7.7 of its 8 reads in
flight ([`keeping.rs:100`](../../../userland/tide_bench/src/keeping.rs#L100 "in flight")); log sha256
2bb22b6792fe5eb38cdebbdc1da602d03d113abd87802da78756494469767d41. That is
89.0% to 89.5% of 6,800 MB/s, the sequential read distributors list for
this part; the Micron data sheet for the U.3 960 GB part is not yet read,
so no rated read is checked.

## A DeepSeek-V3 shaped file end to end (B-R1, B-R2)

Before the 671B and 1T runs, Tide opened a real file of the same shape:
Moonlight-16B-A3B-Instruct Q2_K (gabriellarson/Moonlight-16B-A3B-Instruct-GGUF,
6,582,288,992 bytes, SHA-256 `9acf7c0b7af7d21efc56c70e8bf989fc796184bfb771115726b3ebb0aa4c3934`).
It is a July 2025 conversion: the latent expansion split into `attn_k_b`
and `attn_v_b`, the head widths in the `_mla` keys, sigmoid routing with
a selection bias, IQ4_NL tensors beside the K-quants, and the `kimi-k2`
pre-tokenizer. It has no low-rank query and no expert groups, which only
the tiny model in `tide_engine_proofs` covers
([`model/config.rs:52`](../../../userland/tide_engine/src/model/config.rs#L52 "attn_k_b"),
[`model/experts_read.rs:50`](../../../userland/tide_engine/src/model/experts_read.rs#L50 "expert_group_count")).

Host run, not booted, on 4187eba46 (KVM guest, Xeon @ 2.10GHz, 4 threads,
class X86Amx). The prompt is the Kimi template around "What is the
capital of France? Answer in one sentence.", 19 tokens by `tide-tok`:

```
tide-run MODEL 163587,2482,163601,5376,387,276,10484,318,15383,30,61982,306,1101,23819,13,163586,163588,69702,163601 24 4
tide-run MODEL <same ids> 24 4 best streamed held=1024 cache=1024 predict
```

Both print the same 24 greedy tokens. Decoded by `tide_text`, they read
"The capital of France is Paris." followed by `<|im_end|>`; tide-run does
not stop at the end of a turn, so the tokens after it are a continuation.
Resident: prefill 19 tokens in 7.304 s, decode 23 tokens in 10.311 s
(2.23 tok/s), log SHA-256 `587059848b83c4e88dc6bd293ac29df28040c363c3540d3df4932dd9f44a10c8`.
Streamed with 1 GiB held and 1 GiB of experts kept: 11,990 MiB read,
decode 1.77 tok/s, log SHA-256 `53f0191479d52dc72cd410485c81bc523b8b5f7dbe3f3799f489b851d13c92f4`.
The run checks that the file opens and answers; the speeds are this
guest, not a record ([`0.9.4-what-is-new/tide.md:94`](../../release/0.9.4-what-is-new/tide.md#L94 "Moonlight-16B-A3B")).
