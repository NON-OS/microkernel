# The engine ABI

The engine is Tide, the local inference service every agent asks for tokens.
It is one IPC service, `engine.tide`; the bytes of every call are pinned in
`abi/engine.toml` (version 1), written and read by `userland/tide_abi`, and
held to that file by `userland/tide_abi_proofs`. Nothing leaves the machine:
models, caches and receipts stay local.

## Parts

- [Frames and models](engine-frames.md)
- [Sessions, prefixes and requests, waves and sampling](engine-requests.md)
- [Deterministic mode, receipts, inference records and status](engine-receipts.md)
- [Tiers and agents per machine class](engine-tiers.md)
