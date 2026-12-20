# capsule_driver_storvsc

## Role

`capsule_driver_storvsc` drives Hyper-V synthetic SCSI controller: the
storage VSC a Hyper-V or Azure guest reaches its disks through, over a VMBus
channel. It serves the disks and CD/DVD drives on the controller targets
on the block wire (`NBW1`). The SCSI commands are `nonos_scsi`, the block
wire is `nonos_scsi_serve`, and the channel (its rings, the GPADL, the
open and close) is `nonos_vmbus`. This capsule only speaks the storage
protocol over the channel.

```text
kernel block layer / installer --NBW1 (unit)--> driver.storvsc0
       nonos_scsi_serve -> nonos_scsi (CDB, sense, retries) -> VmHba
          guest ring --signal--> Hyper-V --> host ring (polled)
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules and release](docs/release.md)

## Explicit non-goals today

No sub-channels (one channel, one request at a time), no Fibre Channel
(`FCHBA_DATA`), no rescan on the ENUMERATE_BUS of the host (it is noted), no
interrupts. Generation 1 IDE disks over storvsc are left to `piix_ide`.

## Verification

- Build: `make -B nonos-mk-driver-storvsc`
- Proofs: `cd userland/storvsc_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
