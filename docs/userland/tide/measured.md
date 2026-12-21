# Tide: measured against llama.cpp

Tide decode and prefill on each x86-64 CPU class against llama.cpp, the
model held in memory, at commit 52d4ef64f0; the avx2 and avx512 figures
at 128 tokens are at 307c2f5e76, the mean of six interleaved pairs
([`0.9.4/ai.md:23`](../../release/0.9.4/ai.md#L23 "B-2")). The method and the machine are in
[operations.md](operations.md); every class gives the same bits
([design.md](design.md)), so the figures differ by speed alone.

Machine: an x86-64 KVM guest, Xeon at 2.1 GHz with AVX-512, VNNI and AMX,
4 vCPUs, 4 threads. Model: `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`
(SHA-256 `cc324af0...`,
[`tide_engine/MODELS.md:40`](../../../userland/tide_engine/MODELS.md#L40 "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf")). llama.cpp: commit `00af635`, each class against
the build for its instructions: AVX2 alone for `avx2`, AVX-512 without
VNNI for `avx512`, AVX-512 with VNNI and no AMX for `vnni`, native with AMX
for `amx`. Each
figure is the mean of three interleaved pairs ([`0.9.4/ai.md:22`](../../release/0.9.4/ai.md#L22 "B-1")).

| Command | |
|---|---|
| Tide decode | `tide-run MODEL 100,200,300,400 129 4 CLASS` ([`bin/tide_run.rs:68`](../../../userland/tide_bench/src/bin/tide_run.rs#L68 "usage")) |
| Tide prefill, N tokens | `tide-run MODEL IDS 2 4 CLASS`, IDS N comma-separated ids ([`bin/tide_run.rs:54`](../../../userland/tide_bench/src/bin/tide_run.rs#L54 "prefill")) |
| llama.cpp decode | `llama-bench -m MODEL -p 0 -n 128 -t 4 -r 1` |
| llama.cpp prefill | `llama-bench -m MODEL -p N -n 0 -t 4 -r 1` |

## Tokens per second

Tide / llama.cpp, tokens per second, and the ratio of Tide
([`0.9.4-what-is-new/tide.md:86`](../../release/0.9.4-what-is-new/tide.md#L86 "21.7"),
[`0.9.4-what-is-new/tide.md:89`](../../release/0.9.4-what-is-new/tide.md#L89 "28.3")):

| Class | llama.cpp build | Decode | Prefill 128 | Prefill 512 | Prefill 2048 |
|---|---|---|---|---|---|
| avx2 | AVX2 alone | 21.7 / 19.4 (1.12x) | 113.3 / 91.6 (1.24x) | 135.9 / 109.9 (1.24x) | 111.7 / 88.2 (1.27x) |
| avx512 | AVX-512 without VNNI | 23.6 / 18.1 (1.30x) | 132.8 / 123.5 (1.08x) | 141.2 / 120.7 (1.17x) | 130.9 / 119.2 (1.10x) |
| vnni | AVX-512 with VNNI | 25.6 / 18.7 (1.37x) | 199.2 / 142.5 (1.40x) | 194.4 / 141.1 (1.38x) | 166.5 / 129.6 (1.28x) |
| amx | native, AMX | 28.3 / 18.2 (1.55x) | 231.7 / 185.1 (1.25x) | 282.6 / 236.6 (1.19x) | 191.0 / 177.5 (1.08x) |

## Time to first token

Seconds from the submission of a prompt to its first greedy token: Tide
prefill time against the prompt pass of llama.cpp, which computes the last
row logits alone ([`0.9.4/ai.md:24`](../../release/0.9.4/ai.md#L24 "B-3")).

Seconds, Tide / llama.cpp (the amx row at 2048 tokens is also in
[`0.9.4-what-is-new/tide.md:91`](../../release/0.9.4-what-is-new/tide.md#L91 "10.721")):

| Class | 128 tokens | 512 tokens | 2048 tokens |
|---|---|---|---|
| avx2 | 1.130 / 1.397 | 3.768 / 4.660 | 18.335 / 23.217 |
| avx512 | 0.964 / 1.036 | 3.626 / 4.241 | 15.642 / 17.178 |
| vnni | 0.643 / 0.898 | 2.634 / 3.629 | 12.300 / 15.800 |
| amx | 0.553 / 0.691 | 1.812 / 2.164 | 10.721 / 11.541 |

## Parts

- [Against the machine limits, streaming from the drive, and a DeepSeek-V3 shaped file end to end](measured-limits.md)
