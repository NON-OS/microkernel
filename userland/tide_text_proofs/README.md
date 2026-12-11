# tide_text_proofs

Host proofs for [`tide_text`](../tide_text/README.md), the tokenizer and
chat templates in front of the Tide engine.

- `gguf` builds GGUF vocabularies for the tests to read; the tests cover
  the tokenizer and the chat templates.

```sh
cd userland/tide_text_proofs && cargo test --release
```

12 tests on the host. The comparison with the tokens of llama.cpp on real
vocabularies is the gate described in `tide_text` README (`tide-tok`).
