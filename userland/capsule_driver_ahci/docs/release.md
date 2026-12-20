# capsule_driver_ahci: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

- Claims the AHCI controller through the broker.
- Maps ABAR through `MkMmioMap`.
- Binds the controller interrupt when it can, and polls either way.
- Enables AHCI mode and reads controller-global registers.
- Identifies each SATA disk and records its block capacity, refusing a disk
  whose IDENTIFY block breaks a rule in the failure model.
- Allocates command-list, received-FIS, command-table, PRDT, and data DMA.
- Serves capacity, read, write, and flush requests over IPC.
- Reports implemented ports, signatures, PxIS, PxCMD, PxTFD, PxSERR, PxSACT,
  and PxCI through the service endpoint.
- Fails closed when discovery, claim, MMIO, DMA, or identify setup fails.

## Wire format

Requests use the capsule 20-byte protocol header with magic `NAHC`, version
`1`, operation id, request id, and payload length. Replies use the same header
shape and begin with a 4-byte status word. `OP_CONTROLLER_INFO` returns a
24-byte fixed register summary. `OP_CAPACITY` returns an 8-byte sector count.
`OP_READ_BLOCKS` and `OP_WRITE_BLOCKS` use a 12-byte `lba, sector_count`
request header and fixed 512-byte sectors. `OP_PORT_LIST` returns a 4-byte
count followed by fixed 36-byte port records:

```text
u8 index, u8 implemented, u8 present, u8 kind,
u32 PxSSTS, u32 PxSIG, u32 PxIS, u32 PxCMD,
u32 PxTFD, u32 PxSERR, u32 PxSACT, u32 PxCI
```

`OP_IDENTIFY` takes no payload and returns, after the status word, the record
[`src/protocol/identify_reply.rs`](../src/protocol/identify_reply.rs) lays out: u64 sectors, u32 logical sector
size (512), u8 model length, u8 serial length, two zero bytes, the model in
40 bytes and the serial in 20, printable ASCII trimmed of padding and
zero-filled. With no disk served the reply is `E_NODEV`.

## State ownership

The capsule owns the AHCI claim epoch, ABAR mapping, IRQ grant id, DMA grants,
controller snapshot, port snapshot, command state, and data buffer. The kernel
owns only the broker records and address-space mappings.

## Operating rules

- Keep partition, filesystem, encryption, and cache policy above this driver.
- Any setup failure must unwind DMA, IRQ, MMIO, and device claim in reverse order.

## Release target

The next AHCI target is broader validation: NCQ where supported, serving more
than one disk, timeout recovery, device reset, and repeated real-controller boot
evidence. It remains a driver only: partitions, filesystems, encryption, and
cache policy stay in separate storage capsules.

## Release evidence

Release requires `ich9-ahci` boot validation, port signature proof, teardown
grant-revocation proof, read/write/flush validation, and one real SATA
controller boot dossier.

## Release checklist

- Signed manifest and publisher keys present.
- Kernel mirror embeds and feature-gates `driver.ahci0`.
- QEMU controller probe passes on `ich9-ahci`.
- Teardown proof shows no leaked MMIO/IRQ/device claim.
- Read/write/flush proof passes through the IPC block endpoint.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- GHC.HR clears on the real HBA; the link of every implemented port settles.
- On a machine with several controllers the disk that carries NONOS is the one served; a blank target falls back to the first port that came up.
- IDENTIFY capacity matches the disk; read, write and flush round-trip data.
- A real disk passes the IDENTIFY rules: words 83, 86 and 87 report the 48-bit
  feature set supported and enabled, and a 512e disk reports 512-byte logical
  sectors. A 4096-byte native disk is refused and its port parked; another
  disk, if any, is served.
- Commands finish without stalling on the real HBA: PxTFD shows an idle status
  by the time PxCI clears, so the completion wait never runs to its bound on
  a healthy disk.
- After a command fails (a forced error, or a disk pulled and reseated), the
  next command on the port succeeds: recovery turns FIS receive back on.
- The real HBA writes the full byte count to PRDBC after every healthy read
  and write, so neither is refused as short. Some HBAs may not count at all;
  on such a part every transfer would fail, so check this on each one.
- A command the drive holds past 30 s (a disk deep in its own error recovery)
  answers `E_TIMEDOUT` inside the 35 s of the kernel, the drive is reset with a
  COMRESET, and the next read returns its own sectors.
- A controller whose ABAR is shorter than a full 32-port register file is
  walked without a fault, and ports past the mapped window are not touched.
- A disk still spinning up links within the two second link window and clears
  BSY within ten.
- On an HBA with staggered spin-up (Intel Gemini Lake 8086:31E3 among them) a
  disk is found though PxSSTS read DET = 0 before the spin-up.
- A 2 KiB Intel ABAR and a 1 KiB AMD FCH ABAR map, off a page boundary too.

## Verification

- Build: `make -B nonos-mk-driver-ahci`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: the capsule must not import `crate::drivers`,
  `crate::hardware`, `crate::memory`, `crate::paging`, or use inline PIO/DMA.
- Documentation check: this README is required by the static gate and must
  describe authority, privacy, current surface, release evidence, and non-goals.
- Proofs: `(cd userland/ahci_link_proofs && cargo test --release)`.
- Handbook: [drivers](../../../docs/drivers/README.md),
  [storage](../../../docs/drivers/storage/README.md).
