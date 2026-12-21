# capsule_driver_smbus

Status: wired and signed. The kernel mirror `src/hardware/smbus_capsule` embeds and spawns it under `nonos-capsule-driver-smbus` when the inventory sees `SerialSmbus`, an Intel function of class 0Ch subclass 05h ([`src/userspace/init/spawn_plan/drivers_smbus.rs:23-36`](../../src/userspace/init/spawn_plan/drivers_smbus.rs#L23-L36 "SerialSmbus"), [`src/hardware/inventory/classify_serial_bus.rs:29`](../../src/hardware/inventory/classify_serial_bus.rs#L29 "SerialSmbus")).
`driver.smbus0` is held to the kernel alone until a driver above it needs the bus ([`src/services/registry/held_table.rs:41`](../../src/services/registry/held_table.rs#L41 "KERNEL_ONLY")).
Its trust set is in `nonos-data/trust/capsules`, and the profiles `microkernel-driver-smbus` and `microkernel-full-gui`, the Standard image, carry it ([`Cargo.toml:956-960`](../../Cargo.toml#L956-L960 "microkernel-driver-smbus"), [`Cargo.toml:1274-1290`](../../Cargo.toml#L1274-L1290 "microkernel-full-gui"), [`tools/hardware/coverage_facts.py:25`](../../tools/hardware/coverage_facts.py#L25 "STANDARD")).

## Role

`capsule_driver_smbus` drives the SMBus host of Intel ICH and PCH chipsets, written from the SMBus chapters of the ICH and PCH datasheets, and serves SMBus transfers on `driver.smbus0`.
Its register offsets and bits are recalled from those datasheets and marked unverified in the source ([`userland/capsule_driver_smbus/src/regs.rs:17-20`](src/regs.rs#L17-L20 "unverified")).
It owns the host, not what sits on the bus: SPD EEPROMs, sensors and SMBus touchpads are for drivers above it.

```text
a driver above --NSMB--> driver.smbus0 --PIO grant--> SMBus host --> devices
```

## Device taken

The first record that is vendor 0x8086, class 0x0C, subclass 0x05, with BAR 4 an I/O range of at least 0x10 ports, out of at most 128 listed ([`userland/capsule_driver_smbus/src/discover.rs:26-32`](src/discover.rs#L26-L32 "SMB_BAR"), [`userland/capsule_driver_smbus/src/discover.rs:52-60`](src/discover.rs#L52-L60 "is_i801"), [`userland/capsule_driver_smbus/src/regs.rs:31`](src/regs.rs#L31 "IO_SPAN")).
The iSMT hosts of Atom servers share the class but have no I/O BAR, so they are left out ([`userland/capsule_driver_smbus/src/discover.rs:17-20`](src/discover.rs#L17-L20 "iSMT")).
The broker scopes the claims of `driver.smbus0` to the same class ([`src/hardware/broker/scope_table.rs:51`](../../src/hardware/broker/scope_table.rs#L51 "driver.smbus0")).

## Spawn and authority

Service port 4244, reply port 4245 ([`src/hardware/smbus_capsule/spawn.rs:35-38`](../../src/hardware/smbus_capsule/spawn.rs#L35-L38 "SERVICE_PORT")).
Capabilities `IPC`, `Memory`, `DeviceEnum`, `Driver`, `Pio`, no MMIO, IRQ or DMA ([`src/hardware/smbus_capsule/spawn.rs:54-60`](../../src/hardware/smbus_capsule/spawn.rs#L54-L60 "requested_caps")); required mask `0x118018`, optional `0x100` ([`tools/nix/capsules.json:4467-4468`](../../tools/nix/capsules.json#L4467-L4468 "required_caps")).

## Bring-up, in order

1. Claim the function; an epoch of 0 or less fails the attempt ([`userland/capsule_driver_smbus/src/setup/claim.rs:28-34`](src/setup/claim.rs#L28-L34 "mk_device_claim")).
2. Read the PCI command word; I/O decode must already be on, since the driver sets no command bit ([`userland/capsule_driver_smbus/src/setup/host.rs:48-54`](src/setup/host.rs#L48-L54 "CMD_IO_SPACE")).
3. Read HOSTC (config byte 0x40) and, if needed, set `HST_EN` and clear `I2C_EN`, every other bit as firmware left it ([`userland/capsule_driver_smbus/src/hostc.rs:24-30`](src/hostc.rs#L24-L30 "hostc_wanted"), [`userland/capsule_driver_smbus/src/regs.rs:60-62`](src/regs.rs#L60-L62 "HOSTC_I2C_EN")).
4. Take the port grant on BAR 4 ([`userland/capsule_driver_smbus/src/setup/sequence.rs:36-42`](src/setup/sequence.rs#L36-L42 "pio_grant_into")). If it fails, HOSTC is put back as found ([`userland/capsule_driver_smbus/src/hostc.rs:53-56`](src/hostc.rs#L53-L56 "saved")).
5. Survey: read byte 2 of each SPD address 0x50 to 0x57 with a byte-data read and log each that answers, then one line with the host ids and the count ([`userland/capsule_driver_smbus/src/survey.rs:30-51`](src/survey.rs#L30-L51 "SPD_LAST")). On DDR3 and DDR4 that byte is the DRAM type; on DDR5 it is register MR2 of the SPD hub, so the line names only the byte ([`userland/capsule_driver_smbus/src/survey.rs:17-23`](src/survey.rs#L17-L23 "MR2")).

The claim is released when the `Driver` drops, so a failed attempt gives everything back ([`userland/capsule_driver_smbus/src/setup/claim.rs:37-41`](src/setup/claim.rs#L37-L41 "Drop")).

## IPC protocol

`NSMB` (magic 0x4E534D42), version 1, the 20-byte header of the HD Audio wire with its frame codec mounted by path ([`userland/capsule_driver_smbus/src/wire/header.rs:20-22`](src/wire/header.rs#L20-L22 "NSMB"), [`userland/capsule_driver_smbus/src/wire/mod.rs:20-23`](src/wire/mod.rs#L20-L23 "decode.rs")).
A reply is the header, an `i32` status, then data ([`userland/capsule_driver_smbus/src/server/answer.rs:70-75`](src/server/answer.rs#L70-L75 "STATUS_LEN")).

| Op | Value | Payload | Reply data |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | none | none |
| `OP_INFO` | 2 | none | u16 vendor, u16 device, u16 ports, u16 reserved |
| `OP_TRANSFER` | 3 | address, flags, kind, command, length, then write bytes | length byte, then the bytes read |

Sources: [`userland/capsule_driver_smbus/src/wire/ops.rs:22-33`](src/wire/ops.rs#L22-L33 "OP_TRANSFER"), [`userland/capsule_driver_smbus/src/server/answer.rs:42-67`](src/server/answer.rs#L42-L67 "OP_INFO").
Requests are at most 20 + 5 + 32 = 57 bytes and replies at most 20 + 4 + 1 + 32 = 57 bytes ([`userland/capsule_driver_smbus/src/wire/ops.rs:32-33`](src/wire/ops.rs#L32-L33 "REQUEST_MAX"), [`userland/capsule_driver_smbus/src/xfer/request.rs:22-24`](src/xfer/request.rs#L22-L24 "HEAD")).

The transfer payload: a 7-bit address (above 0x7F refused), flags with only bit 0 (read) allowed, kind 0 to 4 (quick, byte, byte data, word data, block), and a length that must equal what a write carries: 1 for byte data, 2 for word data low first, 1 to 32 for a block, 0 otherwise ([`userland/capsule_driver_smbus/src/xfer/request.rs:40-59`](src/xfer/request.rs#L40-L59 "parse"), [`userland/capsule_driver_smbus/src/xfer/kind.rs:32-38`](src/xfer/kind.rs#L32-L38 "from_wire")).
A send-byte rides in the command register; a receive-byte comes back in `HST_D0` ([`userland/capsule_driver_smbus/src/xfer/plan.rs:52-70`](src/xfer/plan.rs#L52-L70 "plan")).

| Status | Value | Cause | Source |
|---|---|---|---|
| `E_OK` | 0 | done | [`userland/capsule_driver_smbus/src/errno.rs:19`](src/errno.rs#L19 "E_OK") |
| `E_IO` | -5 | host FAILED (after a kill), or a port access refused | [`userland/capsule_driver_smbus/src/errno.rs:23`](src/errno.rs#L23 "E_IO") |
| `E_NXIO` | -6 | no device acknowledged (DEV_ERR) | [`userland/capsule_driver_smbus/src/errno.rs:21`](src/errno.rs#L21 "E_NXIO") |
| `E_AGAIN` | -11 | arbitration lost (BUS_ERR), worth asking again | [`userland/capsule_driver_smbus/src/errno.rs:25`](src/errno.rs#L25 "E_AGAIN") |
| `E_BUSY` | -16 | host running, or its status would not clear | [`userland/capsule_driver_smbus/src/xfer/take.rs:26-38`](src/xfer/take.rs#L26-L38 "E_BUSY") |
| `E_INVAL` | -22 | bad frame, payload on ops 1 or 2, bad transfer, unknown op | [`userland/capsule_driver_smbus/src/server/answer.rs:36-41`](src/server/answer.rs#L36-L41 "E_INVAL") |
| `E_PROTO` | -71 | block count from the device outside 1 to 32 | [`userland/capsule_driver_smbus/src/xfer/buffer.rs:67-70`](src/xfer/buffer.rs#L67-L70 "E_PROTO") |
| `E_NOTSUP` | -95 | block on a host without the 32-byte buffer (before ICH4) | [`userland/capsule_driver_smbus/src/xfer/buffer.rs:39-43`](src/xfer/buffer.rs#L39-L43 "E_NOTSUP") |
| `E_TIMEDOUT` | -110 | no end within 200 ms; the host was killed | [`userland/capsule_driver_smbus/src/xfer/watch.rs:45-48`](src/xfer/watch.rs#L45-L48 "E_TIMEDOUT") |

With more than one error bit set, BUS_ERR wins, then DEV_ERR, then FAILED ([`userland/capsule_driver_smbus/src/xfer/status.rs:48-53`](src/xfer/status.rs#L48-L53 "fault")).
A frame that does not decode is still answered -22 under the op and id it names ([`userland/capsule_driver_smbus/src/server/answer.rs:33-38`](src/server/answer.rs#L33-L38 "refused")).

## One transfer

Take the host (refuse if busy, clear old flags), load address, command and data, start, watch, read out ([`userland/capsule_driver_smbus/src/xfer/engine.rs:34-66`](src/xfer/engine.rs#L34-L66 "carry")).
The watch polls `HST_STS` every 1 ms for at most 200 ms; past that it sets KILL for 2 ms and clears it ([`userland/capsule_driver_smbus/src/xfer/watch.rs:29-31`](src/xfer/watch.rs#L29-L31 "KILL_HELD_MS")). The 200 ms covers the SMBus 2.0 clock stretch and timeout limits plus a 32-byte block at 10 kHz ([`userland/capsule_driver_smbus/src/xfer/watch.rs:17-22`](src/xfer/watch.rs#L17-L22 "200 ms")).
Blocks go through the 32-byte buffer, turned on for the transfer only and with PEC off throughout ([`userland/capsule_driver_smbus/src/xfer/buffer.rs:29-48`](src/xfer/buffer.rs#L29-L48 "AUX_E32B")).
However a transfer ends, the status is written back with `INUSE` set, which gives the host semaphore back to firmware and ACPI ([`userland/capsule_driver_smbus/src/xfer/engine.rs:20-23`](src/xfer/engine.rs#L20-L23 "INUSE"), [`userland/capsule_driver_smbus/src/xfer/engine.rs:37`](src/xfer/engine.rs#L37 "STS_INUSE")).

The serve loop waits in the kernel for each request and answers it; a lost reply leaves the caller to its own timeout ([`userland/capsule_driver_smbus/src/server/run.rs:30-40`](src/server/run.rs#L30-L40 "ipc_reply")).

## Exit codes

No device: `EXIT_ABSENT` (2), nothing claimed. Every attempt failed within the shared 10000 ms budget: `EXIT_GAVE_UP` (6) ([`userland/capsule_driver_smbus/src/main.rs:46-51`](src/main.rs#L46-L51 "start_driver"), [`userland/libc/src/bringup/policy.rs:31-34`](../libc/src/bringup/policy.rs#L31-L34 "EXIT_GAVE_UP"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")).
The failure of a transfer is its reply; the host stays served.

## Testing

`userland/smbus_proofs` mounts the shipping `errno`, `hostc`, `ports`, `regs`, `wire` and `xfer` modules and the request answer by path, and runs them against a model of the host and the devices on its bus ([`userland/smbus_proofs/src/lib.rs:2-21`](../smbus_proofs/src/lib.rs#L2-L21 "mounted"), [`userland/smbus_proofs/src/server.rs:4-5`](../smbus_proofs/src/server.rs#L4-L5 "answer.rs")).

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [The implemented surface, the wire format, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist, and the real hardware bring-up checklist](docs/release.md)

## Explicit non-goals today

No interrupts, no PEC, no I2C block read mode, no byte-by-byte block mode for pre-ICH4 hosts, no SMBus host notify, no slave mode, no AMD FCH SMBus.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/smbus_proofs && cargo test --release)`.
