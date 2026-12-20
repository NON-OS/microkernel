# capsule_driver_buslogic

## Role

`capsule_driver_buslogic` drives the BusLogic MultiMaster SCSI host adapter
(PCI 104b:1040, the BT-958): VirtualBox BusLogic controller and VMware
BusLogic, the controller older guests are configured with. It serves the
disks and CD/DVD drives on its targets on the block wire (`NBW1`). The SCSI
commands are `nonos_scsi` and the block wire is `nonos_scsi_serve`,
shared with every SCSI host driver; this capsule only moves a command
control block through the mailboxes of the adapter.

```text
kernel block layer / installer --NBW1 (unit)--> driver.buslogic0
       nonos_scsi_serve -> nonos_scsi (CDB, sense, retries) -> BtHba
     CCB -> outgoing mailbox --START MAILBOX--> adapter -> incoming mailbox
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No 24-bit (ISA) mailboxes, no scatter-gather, no tagged queueing, no
interrupts, no FlashPoint adapters, no disks past 2^32 blocks.
