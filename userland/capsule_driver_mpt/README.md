# capsule_driver_mpt

## Role

`capsule_driver_mpt` drives the LSI Fusion-MPT SCSI controllers through
their MPI 1.x message interface: the 53C1030 (PCI 1000:0030; VMware LSI
Logic Parallel, the LsiLogic of VirtualBox) and the SAS1068 (1000:0054; VMware
LSI Logic SAS, the LsiLogic SAS of VirtualBox, QEMU `mptsas1068`). VMware
configures one of these for most guests. It serves the disks and CD/DVD
drives on its targets on the block wire (`NBW1`). The SCSI commands are
`nonos_scsi` and the block wire is `nonos_scsi_serve`, shared with every
SCSI host driver; this capsule only moves a SCSI IO request through the IOC.

```text
kernel block layer / installer --NBW1 (unit)--> driver.mpt0
       nonos_scsi_serve -> nonos_scsi (CDB, sense, retries) -> MptHba
  request frame --request FIFO--> IOC --reply FIFO--> context, or a reply frame
```

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

No MPT2/MPT3 controllers (SAS2008 and later: another interface), no chain
or 64-bit SGEs (one 64 KiB buffer below 4 GiB), no events, no config pages,
no task management beyond the reset on a lost request, no interrupts.

## Verification

- Build: `make -B nonos-mk-driver-mpt`
- Proofs: `cd userland/mpt_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
