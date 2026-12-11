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
  15.1 letter and number tables, the version the tables of llama.cpp hold;
  and DeepSeek-V2 (`deepseek-llm`), six patterns in turn each cutting the
  pieces the last left, with C++'s regex rules as llama.cpp runs them (its
  `\s` is the ASCII one, every other space turned into one before
  matching); and that of DeepSeek-V3 (`deepseek-v3`), three patterns in turn
  over the same
  collapsed classes, with the punctuation, symbol and mark tables beside
  the letters and numbers. Its cases come from
  `../tide_text_proofs/pre_ds3_cases.py`, which renders the llama.cpp method
  with Python `re`. Kimi K2 (`kimi-k2`) is split by a port of the handler
  llama.cpp runs for it in place of a pattern, its cases from
  `../tide_text_proofs/pre_kimi_cases.py`, a line for line rendering of
  that handler.
  A vocabulary may lack tokens for the bytes UTF-8 never holds.
  `unicode.py` writes the tables; `unicode.py --check` fails when they are
  stale.
- `Template::detect` tells ChatML, Llama 3, DeepSeek-V2, DeepSeek-V3/R1 and Kimi K2
  from the Jinja template of a file by the markers of llama.cpp, and `render` writes a
  conversation as llama.cpp built-in templates do.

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

On DeepSeek-Coder-V2-Lite vocabulary (`deepseek-llm`) the same eight
files and 300 random strings, and 300 more drawn from Greek, Cyrillic,
full-width punctuation, CJK, Hangul, Arabic digits and every kind of space,
give the tokens of llama.cpp, all of them; Qwen3 and Llama 3.2 give theirs on
the new strings too.

The proofs check the GPT-2 pre-tokenizers against the `regex` module
running the reference pattern on 22 texts, DeepSeek against the split of llama.cpp on 16, BPE order of merges, Llama 3 whole-word
rule, special tokens, decoding, the templates and their detection.
