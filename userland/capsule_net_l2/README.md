# capsule_net_l2

## Role

`capsule_net_l2` is the ethernet and ARP layer of the split network stack. it
sits above one wired NIC driver capsule and below `net.ip` and
`net.dhcp.client`. it frames and unframes ethernet, reports the MAC of the card and
link state, resolves IPv4 next hops with ARP, and keeps the neighbour cache. it
holds no hardware authority of its own: the NIC driver capsule owns the card.

```text
net.ip / net.dhcp.client
    |
    | net.l2 requests over MkIpc (20-byte "NL2\0" envelope)
    v
net.l2 -- ARP cache + ethernet framing --> driver.virtio_net0 | e1000_0 | rtl8169_0 | rtl8139_0
                                           (MkIpcCall to the NIC capsule)
```

the desktop image does not carry it: there `net.core` holds the whole stack in
one capsule. it is built into the `microkernel-net-l2` through
`microkernel-net-ntp` profiles and the `microkernel-input-e2e-ps2` test image.

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist, verification and figures](docs/release.md)

## Explicit non-goals today

- no IP, routing, TCP, UDP, DHCP or DNS: those are the capsules above it.
- no Wi-Fi: only wired cards are candidates.
- no second NIC and no failover during a boot.
- no socket policy and no hardware access of its own.
