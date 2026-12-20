# capsule_driver_vmxnet3

## Role

`capsule_driver_vmxnet3` drives the paravirtual network of VMware adapter
(vmxnet3, PCI 15ad:07b0) in VMware Workstation, Fusion and ESXi, and QEMU
`vmxnet3`. It sends and receives raw Ethernet frames for the stack capsules
and contains no ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing or firewall
policy.

```text
net.core / net.l2
    |
    | raw frame IPC (NNET)
    v
driver.vmxnet3_0 -- shared area + queue DMA --> vmxnet3 (revision 1)
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

No ARP, IP, TCP, UDP, DHCP, DNS, sockets, routing, firewall, multicast, VLAN
tagging, offloads, multiple queues or interrupts.
