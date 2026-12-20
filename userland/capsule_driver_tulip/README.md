# capsule_driver_tulip

## Role

`capsule_driver_tulip` drives the DEC 21140 and 21143 ("tulip", PCI 1011:0009
and 1011:0019): Hyper-V legacy network adapter, which generation 1 virtual
machines use before their synthetic one is up, and QEMU `tulip`. It sends
and receives raw Ethernet frames for the stack capsules and contains no ARP,
IP, TCP, UDP, DHCP, DNS, sockets, routing or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.tulip0 -- CSR window + descriptor DMA --> 21140 / 21143
```

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast group
filtering, interrupts, media selection, or the 21040/21041.
