# capsule_net_dhcp

## Role

`capsule_net_dhcp` is the DHCPv4 client of the split network stack. it runs the
DISCOVER, OFFER, REQUEST and ACK ladder over raw ethernet frames on `net.l2`,
installs the accepted lease into `net.ip`, tells `net.l2` the new address, and
answers lease status to anyone who asks.

```text
net.dhcp.client -- raw DHCP frames over MkIpcCall --> net.l2 --> NIC driver
    |
    `-- accepted lease (address, prefix, gateway) over MkIpcCall --> net.ip
```

it reads the link directly because there is no address yet for `net.ip` and
`net.udp` to receive on. the desktop image does not carry it: there `net.core`
runs DHCP inside smoltcp and registers the `net.dhcp.client` name itself. it is
built into the `microkernel-net-dhcp` and `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` test image.

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- no expiry or renewal timer. the lease runs out unless Settings sends
  `OP_LEASE_RENEW`, and no profile that carries this capsule carries Settings.
- no DHCPv6 and no DHCP server.
- one interface, the one `net.l2` bound.

## Verification

the magic, version and header layout are fixed in `src/protocol`; the op set in
`src/protocol/ops.rs`; the cap mask in `Capsule.mk` and
`src/userspace/capsule_net_dhcp/spawn.rs`. the `MkIpc*` calls are the only
kernel IPC surface the capsule touches (`mk_ipc_recv_from`, `mk_ipc_reply`,
`mk_ipc_call`, `mk_service_lookup`, plus `mk_yield` and `mk_exit`), and the
transaction id comes from `nonos_libc::crypto_random`. `dhcp_proofs` and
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
| `dhcp_proofs` | `cd userland/dhcp_proofs && cargo test --quiet --locked` | 6 passed, 0.18 s |
| `net_proofs` | `cd userland/net_proofs && cargo test --quiet --locked` | 83 passed, 0.47 s |
| `net_dhcp` ELF, stripped | the cargo line above, then `stat -c %s target/x86_64-nonos-user/release/net_dhcp` | 28 072 bytes |
