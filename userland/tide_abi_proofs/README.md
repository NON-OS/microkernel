# tide_abi_proofs

Host proofs for [`tide_abi`](../tide_abi/README.md), the Tide engine ABI.

- `spec` reads `abi/engine.toml`, the pinned description of every frame
  and call.
- The tests hold the codec to that file field by field and show each
  refusal a reader gives.

```sh
cd userland/tide_abi_proofs && cargo test --release
```

25 tests. They run on the host only; the codec they prove is the one the
capsule links.
