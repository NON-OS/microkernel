# Tide: measured against llama.cpp

Tide decode and prefill on each x86-64 CPU class against llama.cpp, the
model held in memory: the avx512 row at commit 1f19f95a33, the others at
9427bae5cc, whose code for those classes is the same. The method and the machine are in
[operations.md](operations.md); every class gives the same bits
([design.md](design.md)), so the figures differ by speed alone.

Machine: an x86-64 KVM guest, Xeon at 2.1 GHz with AVX-512, VNNI and AMX,
4 vCPUs, 4 threads. Model: `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`
(SHA-256 `cc324af0...`). llama.cpp: commit `00af635`, each class against
the build for its instructions: AVX2 alone for `avx2`, AVX-512 with VNNI
and no AMX for `avx512` and `vnni`, native with AMX for `amx`. Each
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
| avx2 | AVX2 alone | 15.6 / 15.8 (0.98x) | 83.4 / 81.3 (1.03x) | 92.6 / 74.8 (1.24x) | 86.8 / 75.7 (1.15x) |
| avx512 | AVX-512 with VNNI | 25.0 / 19.7 (1.27x) | 96.7 / 126.9 (0.76x) | 107.2 / 138.0 (0.78x) | 106.6 / 128.6 (0.83x) |
| vnni | AVX-512 with VNNI | 25.7 / 19.5 (1.32x) | 163.9 / 153.2 (1.07x) | 174.9 / 147.5 (1.19x) | 144.8 / 126.3 (1.15x) |
| amx | native, AMX | 25.7 / 16.6 (1.55x) | 210.0 / 220.9 (0.95x) | 230.7 / 220.5 (1.05x) | 190.0 / 181.6 (1.05x) |

The `avx512` class has no VNNI; the llama.cpp build it meets here uses
VNNI, so its row compares unlike instructions.

## Time to first token

Seconds from the submission of a prompt to its first greedy token: Tide
prefill time against the prompt pass of llama.cpp, which computes the last
row logits alone.

Seconds, Tide / llama.cpp:

| Class | 128 tokens | 512 tokens | 2048 tokens |
|---|---|---|---|
| avx2 | 1.534 / 1.575 | 5.529 / 6.846 | 23.604 / 27.040 |
| avx512 | 1.324 / 1.009 | 4.775 / 3.710 | 19.206 / 15.922 |
| vnni | 0.781 / 0.836 | 2.927 / 3.472 | 14.140 / 16.218 |
| amx | 0.609 / 0.579 | 2.220 / 2.322 | 10.781 / 11.279 |
