# Tide: measured against llama.cpp

Tide decode and prefill on each x86-64 CPU class against llama.cpp, the
model held in memory, at commit 52d4ef64f0; the avx2 and avx512 figures
at 128 tokens are at 307c2f5e76, the mean of six interleaved pairs. The method and the machine are in
[operations.md](operations.md); every class gives the same bits
([design.md](design.md)), so the figures differ by speed alone.

Machine: an x86-64 KVM guest, Xeon at 2.1 GHz with AVX-512, VNNI and AMX,
4 vCPUs, 4 threads. Model: `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`
(SHA-256 `cc324af0...`). llama.cpp: commit `00af635`, each class against
the build for its instructions: AVX2 alone for `avx2`, AVX-512 without
VNNI for `avx512`, AVX-512 with VNNI and no AMX for `vnni`, native with AMX
for `amx`. Each
figure is the mean of three interleaved pairs.

| Command | |
|---|---|
| Tide decode | `tide-run MODEL 100,200,300,400 129 4 CLASS` |
| Tide prefill, N tokens | `tide-run MODEL IDS 2 4 CLASS`, IDS N comma-separated ids |
| llama.cpp decode | `llama-bench -m MODEL -p 0 -n 128 -t 4 -r 1` |
| llama.cpp prefill | `llama-bench -m MODEL -p N -n 0 -t 4 -r 1` |

## Tokens per second

Tide / llama.cpp, tokens per second, and the ratio of Tide:

| Class | llama.cpp build | Decode | Prefill 128 | Prefill 512 | Prefill 2048 |
|---|---|---|---|---|---|
| avx2 | AVX2 alone | 21.7 / 19.4 (1.12x) | 113.3 / 91.6 (1.24x) | 135.9 / 109.9 (1.24x) | 111.7 / 88.2 (1.27x) |
| avx512 | AVX-512 without VNNI | 23.6 / 18.1 (1.30x) | 132.8 / 123.5 (1.08x) | 141.2 / 120.7 (1.17x) | 130.9 / 119.2 (1.10x) |
| vnni | AVX-512 with VNNI | 25.6 / 18.7 (1.37x) | 199.2 / 142.5 (1.40x) | 194.4 / 141.1 (1.38x) | 166.5 / 129.6 (1.28x) |
| amx | native, AMX | 28.3 / 18.2 (1.55x) | 231.7 / 185.1 (1.25x) | 282.6 / 236.6 (1.19x) | 191.0 / 177.5 (1.08x) |

## Time to first token

Seconds from the submission of a prompt to its first greedy token: Tide
prefill time against the prompt pass of llama.cpp, which computes the last
row logits alone.

Seconds, Tide / llama.cpp:

| Class | 128 tokens | 512 tokens | 2048 tokens |
|---|---|---|---|
| avx2 | 1.130 / 1.397 | 3.768 / 4.660 | 18.335 / 23.217 |
| avx512 | 0.964 / 1.036 | 3.626 / 4.241 | 15.642 / 17.178 |
| vnni | 0.643 / 0.898 | 2.634 / 3.629 | 12.300 / 15.800 |
| amx | 0.553 / 0.691 | 1.812 / 2.164 | 10.721 / 11.541 |

## Against the machine limits

Each kernel rate as a share of the limit its work meets, on the same
machine, every figure the best of four runs. The tile kernels of Prefill meet
the core byte multiplier: `tide-peak` runs each class multiplier back
to back with no dependence between results (vpmaddubsw for avx2 and
avx512, vpdpbusd for vnni, tdpbusd for amx) on one core at 2.9 GHz, and
`tide-kernels` runs the kernel on one thread against 128 activations, a
1024 x 3072 matrix in cache. Decode one-row kernels meet memory:
`tide-roofline` reads a 512 MiB buffer on 4 threads (a stream test, best
49.6 GB/s) and runs each kernel over 512 MiB of weights on 4 threads.

Billions of byte products a second, and the share of the limit of the class:

| Class | Limit | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|---|
| avx2 | 188.6 (64 a cycle) | 37.8 (20%) | 76.5 (41%) | 70.8 (38%) |
| avx512 | 367.7 (128 a cycle) | 38.3 (10%) | 104.6 (28%) | 94.4 (26%) |
| vnni | 368.8 (128 a cycle) | 91.0 (25%) | 155.3 (42%) | 114.9 (31%) |
| amx | 2242.0 (1024 a cycle at the clock of the unit) | 83.8 (4%) | 185.4 (8%) | 201.6 (9%) |

Decode, GB/s of weights read, and the share of 49.6 GB/s:

| Class | Q8_0 | Q4_K | Q6_K |
|---|---|---|---|
| avx2 | 40.7 (82%) | 36.1 (73%) | 38.1 (77%) |
| avx512 | 43.3 (87%) | 39.9 (80%) | 44.3 (89%) |
| vnni | 42.0 (85%) | 39.0 (79%) | 44.5 (90%) |
| amx | 45.7 (92%) | 41.4 (83%) | 43.7 (88%) |

The three largest gaps, and what closes each:

- The AMX tile kernels reach 8% to 9% of the unit. Each block of 256
  values folds in f32 with its own activation scale, in block order, so
  its integer sums leave the tiles every block, and the vector fold takes
  about as long as the sixteen tdpbssd of the block. Sum tiles kept across
  blocks would change the bits; two sets of sum tiles, so one block
  multiplies while the one before folds, measured 10% slower. A cheaper
  fold closes it.
- Q8_0 tiles reach 10% to 20% on avx2 and avx512: the weights are
  signed, so each step takes the signs onto the activation (vpsignb)
  before vpmaddubsw and widens every step to i32, three instructions for
  what vpdpbusd does in one. vnni runs the activations offset by 128
  through vpdpbusd, 25%; the rest there is the fold, a multiply and an
  add for each row and activation every 32 values.
- The avx512 tile passes reach 26% to 28% of the multiplier, against 42%
  for vnni: vpmaddubsw and vpmaddwd take two multiplies for each byte
  product vpdpbusd makes in one, and Q6_K repacks its sixteen rows a
  block on every call. A CPU with VNNI runs the vnni class; without it the
  two multiplies are the limit of the ISA, and a pack kept between calls,
  at the cost of its memory, removes the repack.

The decode row kernels prefetch ahead of the row they read: the K-quant
ones 24 blocks ahead, from 12, which took Q4_K from 66% to 74% to the
figures above; the Q8_0 ones 24 groups of eight blocks, without which
they read at 43% to 50%.

## Streaming from the drive (B-7)

B-7 asks Tide to stream weights at 90% of the rated sequential read of the
drive they sit on. Two runs on the same host and file give the two sides.
The rate Tide reads while it decodes a model streamed, nothing held:

    cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-run -- MODEL TOKENS 64 THREADS best streamed

`tide-run` reads the model with O_DIRECT (`userland/tide_bench/src/direct.rs`)
and ends its keeping line with the GB/s it read over the run. What the
drive itself reads, and which drive it is:

    cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
      --bin tide-drive -- MODEL 8

`tide-drive` reads the whole file with O_DIRECT in 8 MiB spans, eight at a
time, and names the block device and its model from sysfs, whose data sheet
gives the rated read. A virtio disk in a KVM guest names no model and its
rate is that of the host, so B-7 is measured on a machine with the NVMe drive
itself. Not yet measured.


## A DeepSeek-V3 shaped file end to end (B-R1, B-R2)

Before the 671B and 1T runs, Tide opened a real file of the same shape:
Moonlight-16B-A3B-Instruct Q2_K (gabriellarson/Moonlight-16B-A3B-Instruct-GGUF,
6,582,288,992 bytes, SHA-256 `9acf7c0b7af7d21efc56c70e8bf989fc796184bfb771115726b3ebb0aa4c3934`).
It is a July 2025 conversion: the latent expansion split into `attn_k_b`
and `attn_v_b`, the head widths in the `_mla` keys, sigmoid routing with
a selection bias, IQ4_NL tensors beside the K-quants, and the `kimi-k2`
pre-tokenizer. It has no low-rank query and no expert groups, which only
the tiny model in `tide_engine_proofs` covers.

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
guest, not a record.
