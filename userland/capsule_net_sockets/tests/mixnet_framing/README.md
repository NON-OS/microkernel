# net-sockets-mixnet-framing

Host cover for the frames a mixnet write is split into, and for what a short
read leaves behind.

The modules are the shipping ones, pulled in by path, so a test cannot pass
against a copy that has drifted from what the capsule runs.

It is a host test crate inside [capsule_net_sockets](../../README.md), kept
apart so it builds without the target of the capsule. It mounts these files of
the capsule:

- `userland/capsule_net_sockets/src/server/handlers/mixnet_frame/mod.rs`
- `userland/capsule_net_sockets/src/server/handlers/mixnet_residual/mod.rs`
- `userland/capsule_net_sockets/src/sockets/types.rs`
