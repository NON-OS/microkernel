# capsule_driver_pcnet

## Role

`capsule_driver_pcnet` drives the AMD PCnet family (Am79C970A PCnet-PCI II
and Am79C973 PCnet-FAST III, PCI 1022:2000): VirtualBox default network
adapter and QEMU `pcnet`. It sends and receives raw Ethernet frames for the
stack capsules and contains no ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing
or firewall policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.pcnet0 -- init block + descriptor DMA --> PCnet
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast group
filtering, interrupts, or the ISA parts (Am79C960/961).

## Verification

- Build: `make -B nonos-mk-driver-pcnet`
- Proofs: `cd userland/pcnet_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
