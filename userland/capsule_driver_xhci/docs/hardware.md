# capsule_driver_xhci: real hardware and what is not supported

What only a boot on real hardware can confirm, and the controllers and features the driver does not support.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, the bounded retry, and the event ring against a producer written from the specification (`userland/xhci_proofs`, `src/event_ring/`); these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- The USBLEGSUP handoff completes on firmware that owns the controller.
- On a machine with a Thunderbolt or second xHCI, ports on both controllers enumerate.
- A keyboard behind a high-speed hub, and a full-speed mouse behind it (TT), enumerate and deliver input.
- An Intel PCH controller binds MSI; its completion waits park on the interrupt.
- A full-speed device with a 64-byte EP0 reads its configuration (Evaluate Context ran).
- A device that STALLs SET_IDLE keeps working: its next control request succeeds.
- Halt, reset, CNR clear and run each finish within their one second bound; the NOOP command completes.
- Ports enumerate; USB keyboards, mice and mass-storage devices bind through the class drivers.
- With MSI-X refused, completion waits sleep after a short yield budget: the capsule does not sit at a full core while a device is slow.
- Well past the 64th event (a long typing session, or a mass-storage copy of a few hundred KiB), keys, mouse moves and transfers keep arriving: the event ring wraps in step with the controller and no wait times out.

## Not supported

- Configuration descriptors and control data stages past 4096 bytes.
- Bulk transfers past 4096 bytes in one request: the mass-storage client
  wire contract is one page per request.
- EP0 request filtering: a class driver may send any request to the slots
  it enabled.
- The Intel xHCI/EHCI port switchover of 7, 8 and 9 series chipsets
  (Panther, Lynx and Wildcat Point, as observed, unverified):
  it writes PCI config 0xD0 and 0xD8, which the kernel config-write
  allowlist refuses. On those machines ports the firmware left routed to
  EHCI stay there. Chipsets from the 100 series (6th generation Core) on,
  and Atom, Celeron and Pentium N parts such as Gemini Lake, have no EHCI.
- An isoch IN batch larger than one reply (video needs a shared-memory
  path), audio feedback endpoints, frame-scheduled isoch TDs, streams, USB
  power management (U1/U2, suspend).
