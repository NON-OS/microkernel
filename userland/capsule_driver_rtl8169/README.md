# capsule_driver_rtl8169

## Role

`capsule_driver_rtl8169` is the Realtek RTL8168/RTL8169 gigabit Ethernet
capsule. It owns MMIO device registers, DMA rings, and raw Ethernet frame
movement. It polls; no interrupt is bound.

```text
net.core / net.l2
    |
    | raw frame IPC
    v
driver.rtl8169_0 -- MMIO / DMA broker grants --> RTL8169 NIC
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release, and the real hardware checklist](docs/release.md)

## Explicit non-goals today

No ARP, IP, DHCP, DNS, TCP, UDP, sockets, routing, firewall, capture store,
or hardware-offload policy is implemented here.

## Verification

- Build: `make -B nonos-mk-driver-rtl8169`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: RTL8169 must stay MMIO-only and must not request PIO
  grants.
- Documentation check: this README is required by the driver docs gate.
- Handbook: [drivers](../../docs/drivers/README.md).
