# capsule_driver_spi_hid

Status: wired and signed. The kernel mirror `src/hardware/spi_hid_capsule` embeds and spawns it under `nonos-capsule-driver-spi-hid`, right after `driver.spi0` and only where an LPSS SPI host is present ([`src/userspace/init/spawn_plan/drivers_spi.rs:25-31`](../../src/userspace/init/spawn_plan/drivers_spi.rs#L25-L31 "spawn_spi_hid"), [`src/userspace/init/spawn_plan/drivers_spi.rs:39-44`](../../src/userspace/init/spawn_plan/drivers_spi.rs#L39-L44 "spawn_driver_spi_hid_capsule")).
Its trust set is in `nonos-data/trust/capsules`. Only the profile `microkernel-driver-spi-hid` names it ([`Cargo.toml:942-945`](../../Cargo.toml#L942-L945 "microkernel-driver-spi-hid")); `microkernel-full-gui` does not, so no shipped image carries it.
It cannot read the firmware record until the held table admits it to `acpi`, which today admits other callers only ([`src/services/registry/held_table.rs:60`](../../src/services/registry/held_table.rs#L60 "driver.i2c_hid0")); until then it says so and leaves.

## Role

`driver.spi_hid0` is HID over SPI: a touchpad or keyboard on the bus the SPI host `driver.spi0` drives, as the firmware serial-bus record names it.
It holds no hardware: spi0 moves its bytes ([`src/hardware/spi_hid_capsule/spawn.rs:54-58`](../../src/hardware/spi_hid_capsule/spawn.rs#L54-L58 "InputSource")).
It fetches the device reports through spi0 and posts them to the kernel input ring with `MkInputEventPost`, decoded by the same code as HID over I2C: the report descriptor parser, gesture engine, feature reports and publish files of `capsule_driver_i2c_hid` are mounted by path ([`userland/capsule_driver_spi_hid/src/hid.rs:19-20`](src/hid.rs#L19-L20 "report_desc"), [`userland/capsule_driver_spi_hid/src/input/mod.rs:17-31`](src/input/mod.rs#L17-L31 "publish"), [`userland/capsule_driver_spi_hid/src/feature/mod.rs:17-28`](src/feature/mod.rs#L17-L28 "input_mode")). Only how a report is fetched is its own.

```text
driver.spi_hid0 -- MkInputEventPost --> kernel input ring --> input_router
   |          |
   | NSPI     | SERIAL (op 9)
   v          v
driver.spi0  capsule_acpi
   | gpio0 EVENTS, under spi0 key
   v
driver.gpio0
```

## Authority and endpoints

Capabilities `IPC`, `Memory`, `InputSource`, debug if built; service port 4534, reply port 4535 ([`src/hardware/spi_hid_capsule/spawn.rs:35-38`](../../src/hardware/spi_hid_capsule/spawn.rs#L35-L38 "SERVICE_PORT"), [`src/hardware/spi_hid_capsule/spawn.rs:55-58`](../../src/hardware/spi_hid_capsule/spawn.rs#L55-L58 "requested_caps")); required mask `0x200018` ([`tools/nix/capsules.json:4187-4188`](../../tools/nix/capsules.json#L4187-L4188 "required_caps")).
Its own endpoint is held to the kernel alone; `driver.spi0` is held to it alone ([`src/services/registry/held_table.rs:45-46`](../../src/services/registry/held_table.rs#L45-L46 "driver.spi_hid0")). It serves no IPC ops.

## Setup, in order

1. Look `driver.spi0` up, up to 10 times 300 ms apart, since spi0 may still be bringing its host up ([`userland/capsule_driver_spi_hid/src/spi/host.rs:27-40`](src/spi/host.rs#L27-L40 "LOOKUP_MS")).
2. `OP_OPEN` on spi0; bytes 8 to 16 of the reply are the key its host goes by ([`userland/capsule_driver_spi_hid/src/spi/host.rs:41-43`](src/spi/host.rs#L41-L43 "OP_OPEN")).
3. Ask `acpi` SERIAL (op 9) for record 0, 1, and so on, at most 64 records, 200 ms per call, until one is a device this driver can run ([`userland/capsule_driver_spi_hid/src/acpi/call.rs:27-50`](src/acpi/call.rs#L27-L50 "RECORDS_MAX"), [`userland/capsule_driver_spi_hid/src/acpi/wire.rs:21`](src/acpi/wire.rs#L21 "OP_SERIAL")).

A record is taken only when every rule below holds ([`userland/capsule_driver_spi_hid/src/acpi/pick.rs:41-51`](src/acpi/pick.rs#L41-L51 "choose"), [`userland/capsule_driver_spi_hid/src/acpi/parse.rs:47`](src/acpi/parse.rs#L47 "HID_NEEDED")):

| Rule | Refusal line |
|---|---|
| all five HID facts present: input header, input body and output addresses, read and write opcodes | not a HID-over-SPI device |
| bus kind SPI (2) and key equal to the spi0 key | on another bus than the one of spi0 |
| 8 data bits, four wires, chip select 0 active low, single SPI mode | asks a wiring spi0 does not drive |
| phase and polarity 0 or 1, clock above 0 Hz | a clock spi0 cannot give |

The interrupt line is kept as (`_UID`, pin) only when the record names a GpioInt ([`userland/capsule_driver_spi_hid/src/acpi/pick.rs:58-62`](src/acpi/pick.rs#L58-L62 "FLAG_GPIO_INT")).
A failed setup logs its reason, then the shared absent line, and exits `EXIT_ABSENT` (2) ([`userland/capsule_driver_spi_hid/src/main.rs:57-63`](src/main.rs#L57-L63 "EXIT_ABSENT")).

## The SPI wire, client side

Calls to spi0 use the NSPI header (magic 0x4E535049, version 1, 20 bytes); a reply payload starts with its status, and anything short or with another magic is `E_IO` (-5) ([`userland/capsule_driver_spi_hid/src/spi/wire.rs:27-37`](src/spi/wire.rs#L27-L37 "TRANSFER_MAX"), [`userland/capsule_driver_spi_hid/src/spi/wire.rs:60-72`](src/spi/wire.rs#L60-L72 "reply")).
Ops used: `OP_OPEN` 2, `OP_TRANSFER` 4 (mode, clock in Hz, up to 4000 bytes full duplex), `OP_DOORBELL` 5 ([`userland/capsule_driver_spi_hid/src/spi/host.rs:47-66`](src/spi/host.rs#L47-L66 "doorbell")). Each call waits 500 ms, against a 100 ms transfer bound in spi0 ([`userland/capsule_driver_spi_hid/src/spi/wire.rs:38-39`](src/spi/wire.rs#L38-L39 "CALL_MS")).

## Device protocol

The HID over SPI v1.0 values come from the shared crate `nonos_spi_hid`, recalled and marked unverified ([`userland/nonos_spi_hid/src/facts.rs:16-21`](../nonos_spi_hid/src/facts.rs#L16-L21 "unverified")).
Every transaction starts with the opcode and 24-bit address the firmware names ([`userland/nonos_spi_hid/src/frame.rs:52-57`](../nonos_spi_hid/src/frame.rs#L52-L57 "read_frame")).
A report read is a 4-byte header at the input header address (version 3, sync 0x5A, body length in 4-byte words, last-fragment bit), then the body at the input body address; a fragment is read and dropped ([`userland/nonos_spi_hid/src/facts.rs:23-33`](../nonos_spi_hid/src/facts.rs#L23-L33 "HEADER_SYNC"), [`userland/capsule_driver_spi_hid/src/report.rs:41-52`](src/report.rs#L41-L52 "h.last")).

Bring-up asks for the 24-byte device descriptor, then the report descriptor, which must be exactly as long as the descriptor says, and fills the shared HID state from them ([`userland/capsule_driver_spi_hid/src/bring_up.rs:38-51`](src/bring_up.rs#L38-L51 "report_desc_len")). Input mode and switches are then set by feature reports, best effort ([`userland/capsule_driver_spi_hid/src/bring_up.rs:52-53`](src/bring_up.rs#L52-L53 "configure_reporting"), [`userland/capsule_driver_spi_hid/src/feature/spi.rs:32-54`](src/feature/spi.rs#L32-L54 "OUT_SET_FEATURE")).
Each answer is awaited for up to 50 reads 10 ms apart, about half a second ([`userland/capsule_driver_spi_hid/src/report.rs:29-30`](src/report.rs#L29-L30 "ANSWER_MS"), [`userland/capsule_driver_spi_hid/src/report.rs:64-75`](src/report.rs#L64-L75 "await_kind")).

## Input path

| Step | Bound | Source |
|---|---|---|
| Read one report; a reset report sends the device back through bring-up | one report per poll | [`userland/capsule_driver_spi_hid/src/input/poll/read_frame.rs:27-39`](src/input/poll/read_frame.rs#L27-L39 "IN_RESET") |
| Shape it as a HID-over-I2C frame: length le16 counting itself, report id if any, report | 256-byte frame buffer | [`userland/capsule_driver_spi_hid/src/shape.rs:22-34`](src/shape.rs#L22-L34 "shape"), [`userland/capsule_driver_spi_hid/src/state/repeat.rs:33`](src/state/repeat.rs#L33 "FRAME_MAX") |
| Drop verbatim repeats: every 4th passes, none past 12 | 4 and 12 polls | [`userland/capsule_driver_spi_hid/src/input/poll/repeat.rs:24-25`](src/input/poll/repeat.rs#L24-L25 "FRAME_REPEAT_MAX") |
| Absolute touch through the field map and gesture engine, else the relative mouse layout, else the boot-mouse guess | 1024 quiet polls before the fallback reopens | [`userland/capsule_driver_spi_hid/src/input/poll/cycle.rs:36-58`](src/input/poll/cycle.rs#L36-L58 "touch_frame"), [`userland/capsule_driver_spi_hid/src/input/poll/touch_frame.rs:24`](src/input/poll/touch_frame.rs#L24 "TOUCH_GATE_POLLS") |

## Loop, retry and exit codes

With a GpioInt line, spi0 is asked for the doorbell each round. Once the line has rung once, a quiet line is looked at again after 2 ms; until then, or with no line, reads go by a 4 ms timer ([`userland/capsule_driver_spi_hid/src/run.rs:32-36`](src/run.rs#L32-L36 "TIMER_MS"), [`userland/capsule_driver_spi_hid/src/run.rs:55-66`](src/run.rs#L55-L66 "doorbell_proven")).
A device not ready is brought up again every 500 ms, at most 20 times in a row, then the driver exits `EXIT_GAVE_UP` (6); a device that came up and later went away starts afresh ([`userland/capsule_driver_spi_hid/src/retry.rs:17-22`](src/retry.rs#L17-L22 "BRING_UP_TRIES"), [`userland/capsule_driver_spi_hid/src/run.rs:42-52`](src/run.rs#L42-L52 "EXIT_GAVE_UP")).
A failed heap init exits 1 ([`userland/capsule_driver_spi_hid/src/main.rs:54-56`](src/main.rs#L54-L56 "mk_exit")).

## Testing

`userland/spi_hid_proofs` tests the protocol core `nonos_spi_hid` and mounts the shipping `acpi` parser and chooser, `retry` and `shape` by path ([`userland/spi_hid_proofs/src/lib.rs:2-10`](../spi_hid_proofs/src/lib.rs#L2-L10 "shape"), [`userland/spi_hid_proofs/src/acpi/mod.rs:2-9`](../spi_hid_proofs/src/acpi/mod.rs#L2-L9 "pick.rs")).
The bring-up, the SPI calls and the poll are not modelled there.
Not tested in this release.

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
