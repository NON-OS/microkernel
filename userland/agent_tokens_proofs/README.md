# agent_tokens_proofs

Host proofs for `agent_tokens`, with no model file needed:

- every byte round-trips through the character of GPT-2 for it, and the common ones are those of GPT-2;
- the Qwen2 pre-tokenizer splits 15 strings exactly as Python `regex` module splits them with
  the expression of the model;
- BPE merges lowest rank first on a vocabulary small enough to check by hand; special tokens are
  matched whole, a prefix of one is not; ids decode back to the text;
- the ChatML layout, and the closed thinking of Qwen3.

```sh
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
```
