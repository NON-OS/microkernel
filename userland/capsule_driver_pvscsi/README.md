# capsule_driver_pvscsi

## Role

`capsule_driver_pvscsi` drives the paravirtual SCSI adapter of VMware (PCI
15ad:07c0): The PVSCSI of VMware, the controller VMware recommends for its
guests, and QEMU `pvscsi`. It serves the disks and CD/DVD drives on its
targets on the block wire (`NBW1`). The SCSI commands are `nonos_scsi` and
the block wire is `nonos_scsi_serve`, shared with every SCSI host driver;
this capsule only moves a command and its data through the rings of the adapter.

```text
kernel block layer / installer --NBW1 (unit)--> driver.pvscsi0
       nonos_scsi_serve -> nonos_scsi (CDB, sense, retries) -> PvHba
          request ring --kick--> adapter --> completion ring (polled)
```

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
