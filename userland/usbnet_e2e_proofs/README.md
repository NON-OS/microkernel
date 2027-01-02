# usbnet_e2e_proofs

Host proofs for USB network adapters from end to end. The class drivers, their service loop `nonos_usbnet::run`, and the device, DHCP and link code of net.core are the shipped files, mounted through `#[path]`. Everything around them is a model. Nothing here ran on hardware or in QEMU.

One thread runs the driver in its shipped loop. The other runs the shipped poll of net.core over smoltcp. Between them goes the real NNET protocol, and below the driver the real wire of driver.xhci0. net.core goes on only once the driver waits again, and both read one clock that only a proof moves, so a run is the same every time.

## What it holds

| Path | Holds |
|---|---|
| `src/driver.rs`, `src/inbox.rs` | the thread of the driver, handed one request at a time |
| `src/host.rs`, `src/port.rs`, `src/host_ops.rs` | driver.xhci0 with its root ports, and its errors for an adapter that is gone or held by another driver |
| `src/kinds/` | RTL8153, AX88179, CDC-NCM, CDC-ECM and RNDIS: the register models and descriptors of their own proof crates, with the framing of each device |
| `src/router.rs`, `src/router_dhcp.rs` | the far end of the cable: ARP, a DHCP server with one address, an echo port |
| `src/world.rs`, `src/client.rs` | net.core bound to the driver, a step of the clock at a time, and a UDP client on it |
| `src/desk.rs` | several adapters on one controller, a driver for each kind, net.core choosing by its shipped sweep |
| `src/rest.rs` | stand-ins for the client tables of net.core |

## What it proves

Each for every adapter.

| File | Property |
|---|---|
| `src/tests/lease.rs` | a lease comes under the drawn station address; full frames come back whole |
| `src/tests/cable.rs` | a pulled cable drops the lease, and its return asks for one again |
| `src/tests/unplug.rs` | an adapter torn out while sending is given back after a bounded number of transfers, its one slot once; put in again it leases with the same station address |
| `src/tests/idle.rs` | an adapter the stack does not use follows its cable, is found gone when torn out and found again, and is kept when only its status endpoint fails, or when it misses a request now and then |
| `src/tests/bind.rs` | a bind that fails once is tried again; an adapter put in late is found |
| `src/tests/boot.rs` | an adapter in its port since before boot leases, also when driver.xhci0 comes up two minutes later or the cable goes in two minutes later |
| `src/tests/torn.rs` | an adapter torn out while receiving is given back, its one slot once, and leases again; torn out at any request of its bind it leaves no slot behind and leases when put back |
| `src/tests/two.rs` | with two adapters of different kinds each driver takes its own, the preferred one carries the lease, and the other takes over when it or its cable is pulled; of two alike the second carries on when the first goes, with a lease of its own, also when calls the stack gave up on are answered first |

The mutants are in `verification/host_mutants/usbnet-e2e.json`.

## Run

```sh
cd userland/usbnet_e2e_proofs && cargo test
```
