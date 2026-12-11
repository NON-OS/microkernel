# agent_tokens

The text of an agent as the tokens of the engine (`abi/engine.toml` speaks tokens), and back.

- `vocab.rs`: the vocabulary a GGUF file carries, read with the GGUF reader of the engine: the
  token strings, which are special, the BPE merges in rank order, the end-of-text token. Only
  byte-level BPE (`gpt2`) with Qwen2 pre-tokenizer is read; any other is refused by name.
- `pre.rs`: The pre-tokenizer expression of Qwen2, written out as a scanner.
- `bpe.rs`: special tokens matched whole; each piece bytes as the characters of GPT-2 (`bytes.rs`),
  merged lowest rank first; ids decoded back to bytes.
- `chat.rs`: a conversation in ChatML up to the turn of the assistant, the thinking of Qwen3 closed.

`no_std` with `alloc`.

## Measured against llama.cpp

Qwen2.5-Coder-1.5B-Instruct (Q4_K_M), the 50 autonomy benchmark prompts with their sealed tests
and 14 strings chosen for their edges (runs of blanks, CRLF, contractions in both cases, digits,
non-Latin text, emoji, special tokens): 114 strings, 38,741 tokens, every id equal to what
the server of llama.cpp gives (`/tokenize`, special tokens parsed), and every string decoded back to
its bytes.

The proofs are in `../agent_tokens_proofs`.
