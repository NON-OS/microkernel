# The engine ABI

The engine is Tide, the local inference service every agent asks for tokens.
It is one IPC service, `engine.tide`; the bytes of every call are pinned in
`abi/engine.toml` (version 1; [`abi/engine.toml:8-10`](../../abi/engine.toml#L8-L10 "version")), written and read by `userland/tide_abi`
([`userland/tide_abi/src/frame.rs:21-22`](../../userland/tide_abi/src/frame.rs#L21-L22 "MAGIC")), and
held to that file by `userland/tide_abi_proofs` ([`userland/tide_abi_proofs/src/spec.rs:19`](../../userland/tide_abi_proofs/src/spec.rs#L19 "ENGINE_TOML")).

## Parts

- [Frames and models](engine-frames.md)
- [Sessions, prefixes and requests, waves and sampling](engine-requests.md)
- [Deterministic mode, receipts, inference records and status](engine-receipts.md)
- [Tiers and agents per machine class](engine-tiers.md)
