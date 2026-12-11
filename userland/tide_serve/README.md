# tide-serve

The agents (`userland/agent_forge`) ask their models through llama.cpp
server: they start it with `-m MODEL --host 127.0.0.1 --port P -t T -c C
-np 1`, wait for `GET /health`, and `POST /v1/chat/completions` with the
conversation, `max_tokens`, `temperature`, `seed` and `stop`, reading back
the content and the token counts. `tide-serve` takes that command line and
answers those endpoints with the Tide engine, so the agents' `--server`
names it instead and nothing else changes.

The figures in this file were measured on a Linux host, not on a booted
NØNOS image. None of them is a release figure. Answer times are withheld
until runs on hardware measure them; what stays is the tokens, the
answers and memory.

- The model is the file `-m` names, or the first part of a split model. It
  rides the tide when it is larger than half the machine memory
  (`--streamed` and `--resident` decide it outright).
- The conversation is rendered in the template the file names and
  tokenized by `tide_text`, as llama.cpp does; the answer ends at the
  model end-of-turn tokens, at a stop text, or at `max_tokens` or the
  context `-c` allows.
- Sampling at temperature 0 is greedy; above it, the engine
  deterministic sampler with the server top-k 40 and top-p 0.95, seeded
  by `seed`, so an answer is a function of its request.
- A `<think>` block opening the answer is returned apart, as
  `reasoning_content`, the way llama.cpp server parts Qwen3 and R1
  thinking from their answers.
- `-np N` lets N requests (at most 64) ride the waves together, each a
  session of its own; `-np 1`, the agents' default, takes one at a time.
  A thread reads the connections, so a request waits only for the waves.
  In deterministic mode the answer of a request is the same alone or beside
  others. LoRA adapters are refused.
- The receipts and records name the model by the SHA-256 of its file (the first part of a split
  model), computed at start; a file not in the signed set
  (`tide_engine/MODELS.md`) is served with a warning on the log.
- `--records DIR` keeps the inference record of every request in DIR as
  `<digest>.bin` and returns the digest in the answer as
  `inference_record` (BLAKE3, hex). `tide-replay MODEL DIR/*.bin` re-runs
  them: proof by re-execution of each answer, not a zero-knowledge proof.

## The prover endpoint

For the proof-agent pilot the prover is DeepSeek-Prover-V2-7B
(`prover-7b` in the model set; qwen3-8b is its fallback). It is installed
only by an explicit action, which keeps the file only at its pinned
digest:

    tide-install https://huggingface.co/unsloth/DeepSeek-Prover-V2-7B-GGUF/resolve/main/DeepSeek-Prover-V2-7B-Q4_K_M.gguf MODELS_DIR

and served as any model is, with records kept:

    tide-serve -m MODELS_DIR/DeepSeek-Prover-V2-7B-Q4_K_M.gguf --port P -np N --records RECORDS_DIR

A proof attempt is one `POST /v1/chat/completions`: the goal as the user
message ("Complete the following Lean 4 code: ..."), `temperature`
and `seed` choosing the attempt, `max_tokens` its length. Every session
is deterministic, so the answer `inference_record` names the record of
how the attempt was found, and a proof Lean accepts carries it.

On the bench host: the first 64 greedy tokens of the prover on a Lean goal
equal those of llama.cpp, with and without flash attention; four attempts sent
at once with `-np 4` gave the same answers and record digests as each
sent alone; and `tide-replay` re-ran all five records written, on the
scalar class, byte for byte (5 of 5). Attempts per hour and tokens per
second at 1, 8 and 16 parallel attempts are speeds, withheld until
hardware runs measure them.

## Gate: the agents' client against Tide

Qwen2.5-Coder-7B-Instruct, its two pinned parts, resident, 4 threads, on
the 4-vCPU Xeon bench host:

| Request | Result |
|---|---|
| The ChatML conversation of the coder check of gate M1, 64 tokens at temperature 0 | 32 prompt tokens, 64 answer tokens, exactly the 64 greedy tokens of llama.cpp |
| "What is the capital of France?", one word asked | "Paris", finish `stop`, 2 answer tokens |
| "Say hi.", temperature 0.7, seed 3 | "Hi there! How can I help you today?", finish `stop` |
| An unknown path; a body that is not JSON | 404; 400 with the reason |

Qwen3-32B Q4_K_M (19.8 GB) on the 15 GiB host rides the tide on its own,
being larger than half the memory: "What is 2+2? /no_think", 12 tokens at
temperature 0, answered "2 + 2 = 4.", the server peak memory 659 MiB.

DeepSeek-Coder-V2-Lite (10.4 GB, `deepseek2`, its own template and
`deepseek-llm` tokenizer) rides the tide the same way: the reverse-a-string
request, 32 tokens at temperature 0, 18 prompt tokens as llama.cpp counts
them, answered at 2.1 GB peak memory.

The agents' own engine client, `agent_forge::engine::Llama` built from
their branch unchanged, given `tide-serve` as its server: it started it,
waited for health, asked for `int add(int a, int b)` at temperature 0 and
got the function, 43 tokens in and 21 out;
asking for a model not installed gives its "no model named" error.
