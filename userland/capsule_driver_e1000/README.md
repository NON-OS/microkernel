# capsule_driver_e1000

## Role

`capsule_driver_e1000` is the Intel 8254x Ethernet driver capsule. It owns the
PCI NIC, MMIO registers, RX/TX DMA rings, and raw Ethernet frame movement.
It deliberately stops at the Ethernet frame boundary.

```text
net.core / net.l2
    |
    | raw Ethernet IPC
    v
driver.e1000_0 -- broker MMIO + DMA rings --> Intel e1000 NIC
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, routing, sockets, firewall, packet capture,
traffic analytics, or RSS/multi-queue policy lives in this capsule.
