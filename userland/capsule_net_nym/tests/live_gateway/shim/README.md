# nonos_libc (live gateway shim)

Host stand-in for the two calls the handshake reaches for. Same signatures
and same return conventions, so the handshake code under test is unmodified.

These were syscalls. ed25519 left ring 0 for everything but boot-chain
verification, so the capsule now calls `nonos_ed25519` through its own
`crypto::ed25519` adapter, and this shim stands in for that instead. The
names are kept because the live-gateway test rig links against them.

It is the `nonos_libc` the live gateway test rig
([../README.md](../README.md)) builds against on the host. No capsule and no
image links it, and it has no tests of its own.
