# capsule_net_ntp

## Role

`capsule_net_ntp` is the SNTP time-sync client, the handle `net.ntp.client`.
when Direct is the network the person chose, it asks one fixed time server for
the time over `net.udp`, checks the reply, and hands the server transmit time
to the kernel with `MkTimeAdjust`. it repeats every 15 minutes. it serves no
requests of its own.

```text
net.ntp.client  (no served endpoint)
    |
    | nonos_route_link::direct_refusal()  -- refused --> keep RTC, look again in 30 s
    |
    | net.udp over IPC: OP_BIND 50123, OP_SEND, OP_RECV (MkIpcCall)
    v
net.udp (net.core, or net.ip -> net.l2) -> NIC driver -> 162.159.200.1:123
    |
    | MkTimeAdjust(unix ms)
    v
kernel wall clock offset (src/syscall/microkernel/time.rs)
```

it is built into the `microkernel-net-ntp` profile and the `nonos-ntp-smoketest`
feature, and is not in the desktop image. the capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- no round-trip delay compensation, slewing, leap second handling, NTS or
  authenticated NTP, IPv6 or server mode.
- no fallback server and no backoff beyond the fixed interval.
- no time over an anonymity network: under Nym or Tor it keeps the RTC time.

## Verification

`Capsule.mk` carries the mask and endpoints. the IPC header is fixed by
`src/udp_client/header.rs`, the SNTP packet and its checks by `src/sntp.rs`, the
timing by `src/main.rs` (`ROUTE_CHECK_MS`, `RESYNC_INTERVAL_MS`) and
`src/sync.rs` (`RESEND_MS`, `EXCHANGE_DEADLINE_MS`), the server and local port by
`src/sync.rs` and `src/state.rs`. `net_proofs` and `route_link_proofs` check the
behavior end to end.
