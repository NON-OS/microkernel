# capsule_driver_cdc_acm

Status: wired and signed. The kernel mirror (`src/hardware/cdc_acm_capsule`)
embeds and spawns it under `nonos-capsule-driver-cdc-acm` wherever the
inventory sees a USB host, after the hub walker. Its trust set is in
`nonos-data/trust/capsules`; `microkernel-full-gui` does not name it, so no
shipped image carries it.

## Role

`driver.cdc_acm0` drives a USB CDC Abstract Control Model function: a USB
serial adapter that speaks the class (microcontroller boards, consoles), or
the AT command port of a modem. It finds the function on the port of any USB host,
root or virtual (behind a hub), and serves one client at a time the bytes
of the line, its settings, DTR and RTS, and what the device says of DCD,
DSR and line errors.

```text
app.terminal --NACM--> driver.cdc_acm0 --bulk IN/OUT, control--> host --> device
                       driver.cdc_acm0 <--SERIAL_STATE (interrupt IN)-- host
```

The function finding, line coding, notifications, the holder and the read
buffer are pure (`src/acm`); the host wire client is `nonos_usbnet`. This
capsule adds the client of the notification endpoint (`src/notify.rs`), the
binding (`src/bind.rs`), the requests (`src/ops.rs`, `src/control.rs`,
`src/session.rs`) and the loop (`src/run.rs`, `src/pump.rs`).

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contracts.md)
- [The implemented surface, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist, and the real hardware bring-up checklist](docs/release.md)

## Explicit non-goals today

No vendor serial chips (FTDI, CP210x, PL2303, CH34x), no devices without a
Union descriptor, no more than one line, no encapsulated commands, no
MBIM or NCM data for modems.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/cdc_acm_proofs && cargo test --release)` and
`(cd userland/kernel_proofs && cargo test --release)`.
