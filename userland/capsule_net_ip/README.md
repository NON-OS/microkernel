# capsule_net_ip

## Role

`capsule_net_ip` is the IPv4 layer of the split network stack. it owns the
interface address and the route table, builds outbound IPv4 packets and hands
them to `net.l2`, and checks inbound packets before passing them up to
`net.udp` and `net.tcp`. it answers ICMP echo requests itself and holds no
hardware authority: the NIC-side authority lives one layer down at `net.l2`.

```text
net.udp / net.tcp
    |
    | net.ip requests over MkIpc (20-byte "NIP4" envelope)
    v
net.ip -- IPv4 parse/build + route table + ICMP echo --> net.l2
                                                         (MkIpcCall to net.l2)
```

the desktop image does not carry it: there `net.core` registers the `net.ip`
name itself and answers ICMP only. it is built into the `microkernel-net-ip`
through `microkernel-net-ntp` profiles and the `microkernel-input-e2e-ps2`
test image.

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

- no IPv6, no fragmentation or reassembly, no forwarding between interfaces.
- no socket layer: `net.udp` and `net.tcp` sit above.
- no dynamic routing: the table changes only through `OP_SET_CONFIG`.
- no hardware access of its own.

## Verification

the magic, version and 20-byte layout are fixed in `src/protocol/header.rs`; the
op set in `src/protocol/ops.rs`; the cap mask in `Capsule.mk` and
`src/userspace/capsule_net_ip/spawn.rs`. the `MkIpc*` calls are the only kernel
surface the capsule touches (`mk_ipc_recv_from`, `mk_ipc_reply`, `mk_ipc_call`,
`mk_service_lookup`, plus `mk_yield` and `mk_exit`). `ip_proofs` and
`net_proofs` check the behavior end to end. see
[the network stack](../../docs/using/wifi-and-networking.md).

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
| `ip_proofs` | `cd userland/ip_proofs && cargo test --quiet --locked` | 14 passed, 0.51 s |
| `net_core_proofs` | `cd userland/net_core_proofs && cargo test --quiet --locked` | 174 passed, 0.55 s |
| `net_proofs` | `cd userland/net_proofs && cargo test --quiet --locked` | 83 passed, 0.47 s |
| `fs_proofs` | `cd userland/fs_proofs && cargo test --quiet --locked` | 507 passed, 1 ignored, 947.46 s |
| `net_ip` ELF, stripped | the cargo line above, then `stat -c %s target/x86_64-nonos-user/release/net_ip` | 28 256 bytes |
