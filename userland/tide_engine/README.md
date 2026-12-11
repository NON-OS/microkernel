# tide_engine

Tide is the engine behind `engine.tide` (`abi/engine.toml`,
`docs/abi/engine.md`): local inference for many patient agents rather than
one impatient person. It reads GGUF models in place, runs the transformer a
layer at a time over a batch of rows from many sessions, keeps each
session KV cache, and samples exactly as the ABI specifies.

It is `no_std` with `alloc` and owns no threads: the caller hands it a
`Pool`. A capsule and `tide_bench` on a host run the same code.

## Layout

| Module | What it holds |
|---|---|
| `gguf` | The header parsed from the first bytes of the file; strings, arrays and tensors stay ranges into it |
| `quant` | f16, Q8_0, Q4_K, Q6_K weights; Q8_0 and Q8_K activations; one dot product per row |
| `model` | the shape of the model, every layer tensors and the file span a layer covers, and where bytes live (`Store`) |
| `forward` | RMS norm, RoPE, batched matmul, causal attention, a layer, logits |
| `kv` | A session f16 KV cache, with truncation for refused drafts |
| `sample` | Greedy and seeded sampling, SplitMix64 draws by position |
| `pool` | The worker interface, and the serial pool |

## Why results do not depend on the batch

Every output element is computed whole by one worker, from the same inputs
in the same order, whatever else shares its batch and however many workers
run. A quantized dot product sums its integer products exactly and adds one
float term per block in block order, so a SIMD kernel that gets the integers
right gets the same bits as the scalar one. The attention f32 dot product
has one fixed order too (`forward::dot8`: eight running sums, multiply then
add, never fused, added pairwise), which an eight-lane register reproduces.
This is what deterministic waves rest on, and `tide_engine_proofs` shows it:
a row computed beside the row of another session, or by 1, 2, 3 or 8 threads,
has the same bits as the row alone, and a prompt run as one batch equals the
prompt run a token at a time.

## Gate M1: the core against llama.cpp

Qwen3-0.6B Q8_0 (`Qwen3-0.6B-Q8_0.gguf`, the pinned SHA-256
`9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031`),
five chat prompts, 64 greedy tokens each. The reference is llama.cpp at the
commit the Qwen guest pins (`00af63567a3ac073919be039db8492f229de5ffc`),
built for AVX2, run with flash attention off and on. The columns count
leading tokens that agree. Host: a 4-vCPU Xeon at 2.1 GHz.

| Prompt | Tide = llama.cpp (no FA) | Tide = llama.cpp (FA) | llama.cpp no FA = FA | Two runs equal | 4 threads = 1 |
|---|---|---|---|---|---|
| Write a C function that reverses a string in place. | 50/64 | 26/64 | 26/64 | yes | yes |
| Explain what a mutex is in two sentences. | 64/64 | 64/64 | 64/64 | yes | yes |
| Write a Python function that returns the n-th Fibonacci number. | 64/64 | 64/64 | 64/64 | yes | yes |
| List three prime numbers greater than 100. | 64/64 | 64/64 | 64/64 | yes | yes |
| Translate 'good morning' into French and German. | 64/64 | 64/64 | 64/64 | yes | yes |

Where Tide parts from llama.cpp, llama.cpp parts from itself sooner: on the
first prompt its two attention paths agree for 26 tokens, Tide and its
plain path for 50. Exact agreement with llama.cpp is not a goal, since its
float sums change with its own kernel choice; agreeing with itself across
runs, threads and batches is, and holds on every prompt.

Speed in this state, scalar kernels on 4 threads: prefill 30 to 40 tokens/s,
decode 8.7 to 9.3 tokens/s. The per-class kernels (gate M2) are next.

Reproduce: `cargo build --release` in `userland/tide_bench`, then
`tide-run MODEL 151644,872,198,... 64 4` prints the token ids.
