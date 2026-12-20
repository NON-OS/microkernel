# capsule_driver_rtl8139

## Role

`capsule_driver_rtl8139` is the Realtek RTL8139 Fast Ethernet capsule. It is a
PIO NIC driver that moves raw Ethernet frames between the device and userland
network capsules.

```text
RTL8139 port BAR -- MkPio* --> driver.rtl8139_0
       |
       +-- MkDmaMap --------> packet buffers
       `-- polled: no interrupt is bound
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [Wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No ARP, IP, DHCP, DNS, TCP, UDP, sockets, routing, firewall, offload policy,
or packet capture facility belongs in this capsule.
