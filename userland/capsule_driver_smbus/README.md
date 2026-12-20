# capsule_driver_smbus

Status: wired and signed. The kernel mirror (`src/hardware/smbus_capsule`)
embeds and spawns it under `nonos-capsule-driver-smbus` (the
`microkernel-driver-smbus` build) when the inventory sees `SerialSmbus`, an
Intel function of class 0Ch subclass 05h. `driver.smbus0` is held to the
kernel alone until a driver above it needs the bus. Its trust set is in
`nonos-data/trust/capsules`, and the Standard image carries it
(`microkernel-full-gui`).

## Role

`capsule_driver_smbus` drives the SMBus host of Intel ICH and PCH chipsets,
written from the ICH and PCH datasheets' SMBus chapters, and serves SMBus transfers on
`driver.smbus0`. It owns the host, not what sits on the bus: SPD EEPROMs,
sensors and SMBus touchpads are for drivers above it.

```text
a driver above --NSMB--> driver.smbus0 --PIO grant--> SMBus host --> devices
```

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [The implemented surface, the wire format, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist, and the real hardware bring-up checklist](docs/release.md)

## Explicit non-goals today

No interrupts, no PEC, no I2C block read mode, no byte-by-byte block mode for
pre-ICH4 hosts, no SMBus host notify, no slave mode, no AMD FCH SMBus.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/smbus_proofs && cargo test --release)`.
