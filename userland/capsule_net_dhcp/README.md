# capsule_net_dhcp

## Role

`capsule_net_dhcp` is the DHCPv4 client of the split network stack. It runs the
DISCOVER, OFFER, REQUEST and ACK ladder over raw ethernet frames on `net.l2`, installs the
accepted lease into `net.ip`, tells `net.l2` the new address
([`acquire.rs:17-18`](src/dora/acquire.rs#L17-L18 "acquire"),
[`send_bootp.rs:17-18`](src/dora/send_bootp.rs#L17-L18 "send")), and answers lease status to
anyone who asks ([`lease_admin.rs:27`](src/server/lease_admin.rs#L27 "OP_LEASE_STATUS")).

```text
net.dhcp.client -- raw DHCP frames over MkIpcCall --> net.l2 --> NIC driver
    |
    `-- accepted lease (address, prefix, gateway) over MkIpcCall --> net.ip
```

It reads the link directly because there is no address yet for `net.ip` and `net.udp` to
receive on: the source IPv4 is the unspecified address before a lease exists
([`checksum.rs:17-20`](src/frame/checksum.rs#L17-L20 "net")). The desktop image does not carry
it: there `net.core` runs DHCP inside smoltcp
([`create.rs`](../capsule_net_core/src/iface/dhcp/create.rs)) and registers the
`net.dhcp.client` name itself ([`register.rs:24`](../capsule_net_core/src/register.rs#L24 "NET_DHCP")).
It is built into the `microkernel-net-dhcp` and `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` and `microkernel-input-e2e-xhci` test images
([`Cargo.toml:1124`](../../Cargo.toml#L1124 "nonos"), [`Cargo.toml:1135`](../../Cargo.toml#L1135 "nonos"),
[`Cargo.toml:1458`](../../Cargo.toml#L1458 "nonos"), [`Cargo.toml:1497`](../../Cargo.toml#L1497 "nonos")).

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- No expiry or renewal timer. The lease is renewed only on `OP_LEASE_RENEW`
  ([`lease_renew.rs:17-18`](src/server/handlers/lease_renew.rs#L17-L18 "OP_LEASE_RENEW")), which
  only `app.settings` may send ([`lease_admin.rs:30`](src/server/lease_admin.rs#L30 "LEASE_ADMINS")),
  and no service in the tree sends it today
  ([`lease_admin.rs:25-26`](src/server/lease_admin.rs#L25-L26 "sends")).
- No DHCPv6 and no DHCP server.
- One interface, the one `net.l2` bound ([`run.rs:17-18`](src/setup/run.rs#L17-L18 "run")).

## Verification

The magic, version and header layout are fixed in `src/protocol`
([`header.rs:19`](src/protocol/header.rs#L19 "MAGIC")); the op set in `src/protocol/ops.rs`
([`ops.rs:19-23`](src/protocol/ops.rs#L19-L23 "OP_HEALTHCHECK")); the cap mask in `Capsule.mk`
([Capsule.mk](Capsule.mk#L16 "CAPSULE_REQUIRED_CAPS")) and
`src/userspace/capsule_net_dhcp/spawn.rs`
([`spawn.rs:56-58`](../../src/userspace/capsule_net_dhcp/spawn.rs#L56-L58 "requested_caps")). The
kernel calls the capsule makes are the IPC wrappers `ipc_recv_from`, `ipc_reply`, `ipc_call` and
`service_lookup_into`, plus `mk_yield` and `mk_exit`
([`runner.rs:22`](src/server/runner.rs#L22 "ipc_recv_from"),
[`respond.rs:61`](src/server/respond.rs#L61 "ipc_reply"),
[`set_config.rs:51`](src/ip_client/set_config.rs#L51 "ipc_call"),
[`main.rs:35`](src/main.rs#L35 "mk_yield")), the lease line through MkDebug
([`announce.rs:17`](src/dora/announce.rs#L17 "MkDebug")), and the transaction id comes from
`nonos_libc::random_fill` ([`global.rs:59-61`](src/state/global.rs#L59-L61 "random_fill")).
`dhcp_proofs` and `net_proofs` mount its protocol, lease line, frames and lease rule
([`lib.rs:23-30`](../dhcp_proofs/src/lib.rs#L23-L30 "path"),
[`lib.rs:41-56`](../net_proofs/src/lib.rs#L41-L56 "path")). See
[the network stack](../../docs/using/wifi-and-networking.md).

## Figures

On a 4-core cloud container at 8cac696ce2. Each test row is the second
`cargo test --quiet --locked` run in the named crate, from a warm dependency
build, at opt-level 1, with the env the proofs runner
(`tools/nonos_proofs_affected`) sets. These are records at that commit; `net_proofs` has
grown since:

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
