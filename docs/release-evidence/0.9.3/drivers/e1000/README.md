# e1000 on QEMU: a DHCP lease through the card

- **Run:** the Standard development image (`tools/nonos-dev-image --profile standard`, the `standard-dev` profile: the drivers of Standard, throwaway keys) of the 0.9.3 tree, booted under QEMU (TCG) with the e1000 model of QEMU in place of the virtio NIC and user-mode networking, 27 October 2026:

```sh
tools/nonos-drive --image target/dev/tree/target/release/standard-dev/nonos.img --out <dir> \
  --qemu-arg=--lane --qemu-arg=nic=e1000 "until:[NET-CORE] lease :1200" "wait:45"
```

- **Result,** from the serial log:

```text
[DRIVER-E1000] capsule spawned
driver.e1000: up, ctrl=00140260 status=80080783
driver.e1000: link up 1000 Mb/s full duplex
[NET-CORE] bind: interface up on driver.e1000_0
[NET-CORE] lease 10.0.2.15/24 gw 10.0.2.2
[NET-CORE] rx batch: 1024 calls, 0 not answered in time, bound 24 ms
```

  - The driver starts only for its own card: every other wired driver says `no controller present, not spawned`.
  - `net.core` binds the interface and the lease is bound: the offer and acknowledgement of the QEMU DHCP server came in through the card, so its receive path works end to end.
  - The `rx batch` line is net.core reading the card with OP_RX_BATCH, and how many calls were answered late (a late batch is kept and sent again, not lost).
  - No line holds a MAC address.
- **Not covered:** traffic past the lease; the run had no outbound network.
