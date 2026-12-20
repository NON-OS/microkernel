# capsule_net_l2: release, verification and figures

This page covers the release target, the release evidence and checklist, and how the capsule is verified, with the measured figures.

## Release target

0.9.2.

## Release evidence

`userland/l2_proofs` runs the request header decode, the reply a refused
frame gets, and the sent ledger: the frame reader, the counts, the drop of the
stalest entry and the pages. `userland/net_proofs` runs the ARP parser and the learning rules.
the `microkernel-net-l2` through `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` image boot the capsule against a real NIC driver
capsule.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c`, kernel mirror requests the
      same three caps.
- [ ] the eight ops answer, and authz refuses `OP_SEND_FRAME`, `OP_POLL_FRAME`,
      `OP_SET_IP` and `OP_LIST_SENT` to a sender that is not the bound owner.
- [ ] ARP learns only solicited, neighbour-valid bindings and never rebinds.
- [ ] `l2_proofs` and `net_proofs` pass.

## Verification

the magic, version and 20-byte layout are fixed in [`src/protocol/header.rs`](../src/protocol/header.rs); the
op set in [`src/protocol/ops.rs`](../src/protocol/ops.rs); the cap mask in `Capsule.mk` and
`src/userspace/capsule_net_l2/spawn.rs`. the `MkIpc*` calls are the only kernel
surface the capsule touches (`mk_ipc_recv_from`, `mk_ipc_reply`, `mk_ipc_call`,
`mk_service_lookup`, plus `mk_yield` and `mk_exit`). `l2_proofs` and
`net_proofs` check the behavior end to end. see
[the network stack](../../../docs/using/wifi-and-networking.md).

## Figures

On a 4-core cloud container at 8cac696ce2. Each test row is the second
`cargo test --quiet --locked` run in the named crate, from a warm dependency
build, at opt-level 1, with the env the proofs runner
(`tools/nonos_proofs_affected`) sets:

```sh
CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1 \
cargo test --quiet --locked
```

The ELF row builds for x86_64-nonos-user with the cargo line
`nonos-mk/capsule.mk` runs, from the capsule directory:

```sh
RUSTFLAGS=-Zlocation-detail=none cargo build --release \
  --target ../x86_64-nonos-user.json \
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
```

| What | Command | Result |
|---|---|---|
| `l2_proofs` | `cd userland/l2_proofs && cargo test --quiet --locked` | 8 passed, 0.42 s |
| `net_proofs` | `cd userland/net_proofs && cargo test --quiet --locked` | 83 passed, 0.47 s |
| `kernel_proofs` | `cd userland/kernel_proofs && cargo test --quiet --locked` | 2 959 passed, 55.45 s |
| `fs_proofs` | `cd userland/fs_proofs && cargo test --quiet --locked` | 507 passed, 1 ignored, 947.46 s |
| `net_l2` ELF, stripped | the cargo line above, then `stat -c %s target/x86_64-nonos-user/release/net_l2` | 46 720 bytes |
