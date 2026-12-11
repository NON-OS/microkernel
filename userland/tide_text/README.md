# tide_text

The ABI of the Tide engine speaks tokens. `tide_text` is the text side a host
or the engine capsule puts in front of it: the tokenizer and the chat
template the GGUF file of a model carries, `no_std` with `alloc`.

- `Tokenizer::read(&gguf)` reads a byte-level BPE vocabulary (GGUF
  `gpt2` model): tokens, types, merges, BOS and the tokens that end a turn.
- `encode` cuts out the special tokens a text names, longest first, then
  pre-tokenizes the rest and runs BPE on each word; `decode` gives the bytes
  back, control tokens giving none.
- Pre-tokenizers: Qwen2 (`qwen2`, `deepseek-r1-qwen`) and Llama 3
  (`llama-bpe`), the pattern of the GPT-2 family written as code with Unicode
  15.1 letter and number tables, the version the tables of llama.cpp hold.
  `unicode.py` writes the tables; `unicode.py --check` fails when they are
  stale.
- `Template::detect` tells ChatML, Llama 3, DeepSeek-V2 and DeepSeek-V3/R1
  from the Jinja template of a file by the markers of llama.cpp, and `render` writes a
  conversation as llama.cpp built-in templates do.

DeepSeek-Coder-V2 `deepseek-llm` pre-tokenizer, a cascade of patterns,
comes with the architecture of that model; until then its file is refused
(`TextError::Unknown`).

## Gate: llama.cpp tokens

`tide-tok` (in `userland/tide_bench`) prints the tokens of a file; a program on
the library of llama.cpp (`llama_tokenize`, special tokens parsed, BOS as the
vocabulary asks) prints those of llama.cpp. On the vocabulary of Qwen3-0.6B (Qwen2
pre-tokenizer) and Llama-3.2-1B-Instruct (Llama 3):

| Text | Qwen3 tokens | Llama 3 tokens | Equal |
|---|---|---|---|
| engine/hibernate.rs | 1185 | 1170 | both |
| tide_engine/README.md | 6923 | 6306 | both |
| contractions, digits, fractions, CR/LF runs | 70 | 61 | both |
| Japanese, Chinese, Korean, Hindi, Arabic with marks, Greek, Cyrillic | 81 | 61 | both |
| emoji sequences, zero-width and full-width spaces | 40 | 50 | both |
| chat markup with special tokens inline | 52 | 61 | both |
| whitespace runs | 22 | 21 | both |
| apostrophes | 30 | 31 | both |
| 300 random strings of the above, each vocabulary | | | 600 of 600 |

The proofs check the pre-tokenizers against the `regex` module running the
reference pattern on 22 texts, BPE order of merges, Llama 3 whole-word
rule, special tokens, decoding, the templates and their detection.
