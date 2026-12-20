# capsule_driver_virtio_net

## Role

`capsule_driver_virtio_net` is the virtio network driver capsule. It sends and
receives raw Ethernet frames and exposes the frame service to userland network
capsules. It does not contain ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing,
or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC
    v
driver.virtio_net0 -- virtqueue DMA --> virtio-net device
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [Wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, NAT, packet
capture, or traffic analytics live in this capsule.
