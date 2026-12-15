# net-core-ipc-framing

Host cover for the framing net.core reads requests through.

The modules are the shipping ones, pulled in by path, so a test cannot pass
against a copy that has drifted from what the capsule runs.

It is a host test crate inside [capsule_net_core](../../README.md), kept
apart so it builds without the target of the capsule. It mounts these files of
the capsule:

- `userland/capsule_net_core/src/device/batch_frames.rs`
- `userland/capsule_net_core/src/protocol/errno.rs`
- `userland/capsule_net_core/src/server/handlers/tcp/recv_cap.rs`
- `userland/capsule_net_core/src/server/parse_req.rs`

```
cargo test --manifest-path userland/capsule_net_core/tests/ipc_framing/Cargo.toml
```

12 tests. The CI lane is `userland/capsule_net_core/tests/ipc_framing`
(`tools/nix/test-lanes.json`).
