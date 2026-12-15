# net-sockets-connect-pending

Host cover for what the serve loop decides about a waiting connect.

The module is the shipping one, pulled in by path, so a test cannot pass
against a copy that has drifted from what the capsule runs.

It is a host test crate inside [capsule_net_sockets](../../README.md), kept
apart so it builds without the target of the capsule. It mounts these files of
the capsule:

- `userland/capsule_net_sockets/src/server/handlers/connect/pending/verdict.rs`
