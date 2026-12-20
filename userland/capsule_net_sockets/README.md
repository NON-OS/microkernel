# capsule_net_sockets

## Role

`capsule_net_sockets` is the socket service, the handle `net.sockets`. it gives
application capsules one socket API over IPC and turns each request into calls
on the transports: `net.tcp` for streams, `net.udp` for datagrams, `net.nym`
for mixnet sockets, and `net.dns` for names. the kernel has no socket syscalls;
handles, ownership and dispatch live here.

```text
application capsule (browser, Linux personality, SDK programs)
    |
    | NSKT requests over IPC (MkIpcRecvFrom -> MkIpcReply)
    v
net.sockets -- per-pid handle table --> net.tcp / net.udp / net.nym / net.dns
                                        (MkIpcCall with timeout)
```

it is in the desktop image, where `net.tcp`, `net.udp` and `net.dns` all
resolve to `net.core`, and in the `microkernel-net-sockets`,
`microkernel-net-nym` and `microkernel-input-e2e-ps2` profiles. the capsule
catalog is
[docs/using/apps.md](../../docs/using/apps.md).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state and rules](docs/runtime.md)

## Release target

0.9.2.

## Release evidence

`userland/sockets_proofs` runs the table per-client share, the take-out of
ended clients' sockets, a random open, close and end run, and the reply a
refused frame gets.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c`.
- [ ] the server answers unknown ops with `E_BAD_OP` (`src/server/runner.rs`).
- [ ] `sockets_proofs` passes.
- [ ] the kernel mirror `src/userspace/capsule_net_sockets` requests the same
      mask plus optional Debug.

## Explicit non-goals today

- it reads the network route for two things only: a name lookup (above) and
  a listener. An outbound stream socket here is a direct connection whatever
  network the person chose; callers that follow the choice decide before
  they come here.
- `OP_LISTEN` from any sender but nsh.front is a loopback listener (above).

The cost of Loopback, measured on the host by sockets_proofs' `loopback_rate`
(`cargo test --release loopback_rate -- --ignored --nocapture`): 512 MiB
through the queues of one loopback stream, sent and read in turn, on a 4-CPU
Xeon at 2.30 GHz, 2026-12-06. It is the part of the service alone: each send
and read on a booted machine adds an IPC round trip to net.sockets, which
these figures leave out.

| Send size | Throughput |
|---|---|
| 1500 B | 1845 MiB/s |
| 16 KiB | 12 426 MiB/s |
| 64 KiB | 17 510 MiB/s |

- no IPv6, no TLS, no raw sockets.

## Verification

`Capsule.mk` carries the mask and endpoints. the 20 byte header is fixed by
`src/protocol/header.rs`, the ops by `src/protocol/ops.rs`, the table bounds by
`src/sockets/table/`. `sockets_proofs` checks the handle table, the reaper and
the refused-frame reply end to end.
