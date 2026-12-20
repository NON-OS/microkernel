# capsule_net_tcp

## Role

`capsule_net_tcp` is the TCP layer of the split network stack, the handle
`net.tcp`. it owns the connection table, the TCP state machine, retransmission,
congestion control and the stream buffers. it sits above `net.ip` and below
`net.sockets`, and the kernel holds no TCP state.

```text
net.sockets
    |
    | NTCP requests over IPC (MkIpcRecvFrom -> MkIpcReply)
    v
net.tcp -- TCBs + TCP state machine + timers --> net.ip (MkIpcCall)
    |
    v
net.ip -> net.l2 -> NIC driver
```

the desktop image does not carry it: there `net.core` registers the `net.tcp`
name and answers with smoltcp. it is built into the `microkernel-input-e2e-ps2`
test image. the capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

## Parts

- [The microkernel contract, the interface contract, authority, privacy, lifecycle, failures and the implemented surface](docs/contract.md)
- [The wire format, state ownership, operating rules, release and verification](docs/release.md)
