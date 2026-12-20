# tide_engine: batch independence and gate M1

Why a row gives the same tokens in any batch, and how the core was checked against llama.cpp.

## Why results do not depend on the batch

Every output element is computed whole by one worker, from the same inputs
in the same order, whatever else shares its batch and however many workers
run. A quantized dot product sums its integer products exactly and adds one
float term per block in block order, so a SIMD kernel that gets the integers
right gets the same bits as the scalar one. The attention f32 dot product
has one fixed order too (`kernels::dot8`: eight running sums, each step one
fused multiply-add, added pairwise), which an eight-lane register reproduces.
This is what deterministic waves rest on, and `tide_engine_proofs` shows it:
a row computed beside rows of other sessions, or by 1, 2, 3 or 8 threads,
has the same bits as the row alone, and a prompt run as one batch equals the
prompt run a token at a time.

## Gate M1: the core against llama.cpp

Qwen3-0.6B Q8_0 (`Qwen3-0.6B-Q8_0.gguf`, the pinned SHA-256
`9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031`),
five ChatML prompts, 64 greedy tokens each. The reference is llama.cpp at
`00af63567a3ac073919be039db8492f229de5ffc`, built for AVX2 alone, run with
flash attention off and on (`llama-completion -n 64 --temp 0 -fa off|on`);
its text is tokenized by `tide-tok` to set beside the ids of Tide. The columns
count leading tokens that agree. Host: a 4-vCPU Xeon at 2.1 GHz.

| Prompt | Tide = llama.cpp (no FA) | Tide = llama.cpp (FA) | llama.cpp no FA = FA | Two runs equal | 4 threads = 1 |
|---|---|---|---|---|---|
| Write a C function that reverses a string in place. | 63/64 | 63/64 | 64/64 | yes | yes |
| Explain what a mutex is in two sentences. | 6/64 | 6/64 | 33/64 | yes | yes |
| Write a Python function that returns the n-th Fibonacci number. | 63/64 | 63/64 | 64/64 | yes | yes |
| List three prime numbers greater than 100. | 28/64 | 2/64 | 2/64 | yes | yes |
| Translate 'good morning' into French and German. | 63/64 | 63/64 | 64/64 | yes | yes |

A count of 63 is the whole run: the 64th token is cut mid-word in
the text of llama.cpp, so its tokenization differs there. On the fourth prompt
the flash path of llama.cpp repeats `<think>`; where Tide parts from llama.cpp
elsewhere, the two paths part of llama.cpp too. Exact agreement with
llama.cpp is not a goal, since its float sums change with its own kernel
choice and the attention of Tide fuses each multiply-add (`kernels::fused`);
agreeing with itself across runs, threads, batches and classes is, and
holds on every prompt.

Llama, whose heads rotate adjacent pairs and whose Llama 3 files divide
the angle of each pair by a `rope_freqs` factor: Llama-3.2-1B-Instruct Q8_0
(`bartowski/Llama-3.2-1B-Instruct-GGUF`, 1321083008 bytes), the first
prompt above in the chat template of Llama 3 with its system header, 128
greedy tokens: Tide gives llama.cpp plain-path tokens, all 128;
the flash path parts of llama.cpp from them at token 111. This is the layout
the R1 Llama 70B planner uses.

A model split across files: Qwen2.5-Coder-7B-Instruct Q4_K_M, the two
gguf-split parts the model set pins (digests checked), the ChatML prompt
"Write a C function that reverses a string in place." with a system
line, 64 greedy tokens: Tide gives llama.cpp flash-path tokens, all 64,
and parts from its plain path at token 46, where the two paths of llama.cpp
part. Streamed through the tide, the parts read as one span and the
receipts of two sampled sessions are the resident ones (4f52f65b...), at
977 MiB peak memory for the 4.7 GB model.

Reproduce: `cargo build --release` in `userland/tide_bench`, then
`tide-tok MODEL PROMPT` gives the prompt ids and `tide-run MODEL
IDS 64 4` prints those of the output.
