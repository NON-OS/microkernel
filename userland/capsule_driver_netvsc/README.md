# capsule_driver_netvsc

## Role

`capsule_driver_netvsc` drives Hyper-V synthetic network adapter: the
network VSC a Hyper-V or Azure guest reaches its network through, over a
VMBus channel. It serves Ethernet frames to net.core on the NNET wire,
through `nonos_usbnet` frame service. The channel (rings, GPADLs, open and
close) is `nonos_vmbus`; this capsule speaks NVSP and RNDIS over it.

```text
net.core --NNET--> driver.netvsc0 -- nonos_usbnet::nnet --> Net (Nic)
   send buffer section --SEND_RNDIS_PACKET--> Hyper-V --transfer pages--> receive buffer
```

## Parts

- [Contracts, authority and privacy, and the station address](docs/contract.md)
- [The runtime lifecycle, failures and operating rules](docs/lifecycle.md)
- [Release target, evidence, checklists and verification](docs/release.md)
