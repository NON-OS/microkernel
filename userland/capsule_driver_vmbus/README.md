# capsule_driver_vmbus

## Role

`capsule_driver_vmbus` is the VMBus core: the guest side of Hyper-V
device bus, which carries every synthetic device (network, SCSI, video,
keyboard, mouse) and the integration services. It also runs on QEMU
`vmbus-bridge`. The core:
- contacts the host through the kernel SynIC calls;
- agrees a VMBus version;
- takes the channel offers of the host;
- keeps the bus: offers added later are kept, withdrawn ones released.

It opens no channel. A storage or network channel is given a record of its
own (`MkHvChannel`) for its driver to claim and drive; from then on the
kernel keeps the core from that channel. No host service is ever given, so
none is on.

```text
host --SynIC SINT 2 (MkHvRecv)--> driver.vmbus0 --MkHvPost--> host
       contact, version, offers, withdrawals
driver.vmbus0 --MkHvChannel(relid)--> kernel: a channel record for its driver
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

Opening channels, which is each channel driver (storvsc, netvsc); the
integration services; keyboard, mouse and video channels, until their
drivers exist.
