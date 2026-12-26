# capsule_driver_usb_hid

## Role

`capsule_driver_usb_hid` is the USB HID class capsule. It asks `driver.xhci0`
for the devices on the root ports and on the virtual ports driver.usb_hub0
gives for devices behind hubs, binds boot keyboard and boot mouse interfaces,
and binds any other HID interface only when its report descriptor names keys,
media keys or a pointer it reads, or lays out a joystick or game pad, read as
a gamepad. It polls their interrupt-IN endpoints through the controller and
posts each decoded key,
motion and button event to the kernel input ring with `MkInputEventPost`.

```text
USB keyboard / mouse / tablet / touchscreen / media keys
        |
        v
driver.xhci0 -- EP0 descriptors, control and interrupt-IN transfers
        |
        v
driver.usb_hid0 -- MkInputEventPost --> kernel input ring --> input_router
```

The capsule is not a host-controller driver. PCI enumeration, MMIO, IRQ,
DMA, xHCI command rings, event rings, port reset, slot lifecycle, endpoint
configuration, and interrupt-transfer scheduling remain in `driver.xhci0`.

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state, operating rules and release](docs/release.md)
- [Real hardware: the bring-up checklist and notes](docs/hardware.md)

## Explicit non-goals today

Vendor HID layouts (no vendor gamepad protocols), force feedback and output
reports to pads, bitmap (n-key rollover) keyboards, multitouch past the first
contact, touchpads, boot reports over 8 bytes, report-protocol and gamepad
reports over 64 bytes (the most one `driver.xhci0` read returns), report
descriptors over 512 bytes, endpoint
scheduling, USB hub traversal (those of driver.usb_hub0), USB suspend and
compositor focus policy do not live in this slice. Boot interfaces stay in
boot protocol. Caps, Num and Scroll Lock LEDs wait on D10: they need a
SET_REPORT whose one-byte data stage `driver.xhci0` control transfer cannot
carry yet (it takes the setup packet alone and sends a zeroed data stage),
and the EP0 contract work of D10 adds OUT data stages. The loop still asks each
endpoint over IPC; completions sent by `driver.xhci0` would let it sleep
until one comes.

## Verification

- Build: `make -B nonos-mk-driver-usb-hid`
- Kernel profile: `cargo check --no-default-features --features
  microkernel-driver-usb-hid`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: no `Driver`, `DeviceEnum`, `Mmio`, `Irq`, `Dma`, or `Pio`
  capability appears in `Capsule.mk`.
- Host proofs: `cd userland/usb_proofs && cargo test --release` runs the
  shipping descriptor walks, binding rules, interrupt read length and pace,
  the keyboard, mouse, report-descriptor and button decodes, per-interface
  state, unplug release and the gamepad layouts against malformed and hostile
  input: exhaustive edges, seeded fuzz of each surface, and a named boundary
  set. Breaking any of those rules in this source fails a proof.
  `userland/usb_proofs/README.md` says what each proves.
- Runtime proof target: QEMU `qemu-xhci` keyboard and pointer device, with
  descriptor classification and input events confirmed on serial.
- Handbook: [drivers](../../docs/drivers/README.md),
  [compositor](../../docs/using/desktop.md).

