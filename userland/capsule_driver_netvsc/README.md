# capsule_driver_netvsc

## Role

`capsule_driver_netvsc` drives the Hyper-V synthetic network adapter: the network VSC a
Hyper-V or Azure guest reaches its network through, over a VMBus channel. It serves Ethernet
frames to net.core on the NNET wire, through the frame service of `nonos_usbnet`
([`serve.rs:17-18`](src/serve.rs#L17-L18 "NNET"), [`nic.rs:17`](src/nic.rs#L17 "NNET")). The
channel (rings, GPADLs, open and close) is `nonos_vmbus`
([`lib.rs:17-23`](../nonos_vmbus/src/lib.rs#L17-L23 "VMBus"),
[Cargo.toml](Cargo.toml#L25-L26 "nonos_usbnet")); this capsule speaks NVSP and RNDIS over it
([`nvsp.rs:17`](src/nvsp.rs#L17 "VSP"), [`rndis.rs:17`](src/rndis.rs#L17 "RNDIS")).

```text
net.core --NNET--> driver.netvsc0 -- nonos_usbnet::nnet --> Net (Nic)
   send buffer section --SEND_RNDIS_PACKET--> Hyper-V --transfer pages--> receive buffer
```

A frame goes out as SEND_RNDIS_PACKET naming a section of the send buffer
([`nvsp.rs:57-60`](src/nvsp.rs#L57-L60 "SEND_RNDIS_PACKET")), and every receive is a
transfer-pages packet naming ranges of the receive buffer
([`link.rs:19-20`](src/link.rs#L19-L20 "transfer")). The handle `driver.netvsc0` is
[Capsule.mk](Capsule.mk#L9 "CAPSULE_HANDLE").

## Parts

- [Contracts, authority and privacy, and the station address](docs/contract.md)
- [The runtime lifecycle, failures and operating rules](docs/lifecycle.md)
- [Release target, evidence, checklists and verification](docs/release.md)
