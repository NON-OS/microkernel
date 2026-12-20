# capsule_driver_nvme: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_nvme`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_nvme](../README.md).

## Wire format

Requests use the `NNVM` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. Controller-info
returns 52 bytes. Identify Controller returns 88 bytes of selected fields.
Identify Namespace returns 36 bytes for the served namespace, its NSID first
and its LBA size in bytes at offset 28. Raw 4096-byte identify pages
remain internal DMA data unless a later protocol explicitly exposes them.
SMART / health returns 177 bytes of selected fields, including the controller
warning bits, composite temperature, spare percentage, lifetime counters, media
errors, and error-log count. `OP_CAPACITY` returns an 8-byte LBA count.
`OP_READ_BLOCKS` and `OP_WRITE_BLOCKS` use a 12-byte `lba, count` request
header (u64 then u32, little endian), both in the LBAs of the namespace, never
512-byte sectors: a write carries `count * lba_size` data bytes and a read
answers with as many. `OP_CAPACITY` counts the same LBAs. One request moves at
most what the 32 KiB data buffer holds at that size and what MDTS allows
(64 LBAs of 512 bytes, 8 of 4096, fewer under a small MDTS). A client that
counts 512-byte sectors scales by `lba_size / 512` and reads, patches and
writes back an LBA it covers in part, as the kernel client does
(`src/hardware/nvme_capsule/client/lba_map.rs`).

## State ownership

The capsule owns the controller claim epoch, BAR0 mapping, MSI-X grant, admin
queues, IO queues, identify DMA, health DMA, PRP list, sector data buffer,
controller snapshot, and namespace snapshot. The kernel owns capability
validation, grant records, IRQ routing, and teardown only.

## Operating rules

- Keep namespace and controller command logic inside the capsule.
- Do not parse partitions, filesystems, or encrypted volume headers here.
- Every setup phase must have reverse-order rollback.

## Release target

The next NVMe target is wider validation: namespace scanning, multi-queue
support, PRP boundary stress, timeout/error recovery, MSI-X completion
handling under load, teardown rollback, and one real NVMe controller boot. It
does not parse partitions, filesystems, encryption headers, or application data.

## Release evidence

Release requires QEMU `-device nvme` identify validation, IO queue creation
validation, single read/write/flush proof, PRP boundary tests, teardown DMA
revocation, and one real NVMe controller boot.

## Release checklist

- Signed manifest and publisher trust entries present.
- Kernel mirror embeds and feature-gates `driver.nvme0`.
- QEMU identify validation reports the controller and its first active NSID.
- IO queue creation and single read/write/flush validation pass.
- PRP/SGL boundary tests pass.
- Teardown proof shows admin and IO DMA grants are revoked.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- CSTS.RDY follows CC.EN within the CAP.TO of the controller on the real drive, including a drive whose CAP.TO is over 10 (5 s) brought up after an unclean shutdown.
- The doorbell window check takes the real drive: BAR0 as the broker maps it (below any MSI-X table) holds the I/O completion doorbell at the CAP.DSTRD of the drive.
- A namespace formatted with metadata, or with more than 16 LBA formats and one past the 16th selected, comes up with no I/O queue and identify and health still answer.
- Identify controller, identify namespace and the SMART log read back sensible values; both 512 and 4096 byte LBA formats get an I/O queue.
- Read, write and flush round-trip data on a scratch namespace; an error completion is reported to the caller without wedging the queue.
- With MSI-X refused the driver polls and still completes I/O.
- An I/O command that never completes ends, after its 30 s, in one console
  line naming how recovery ended, and a drive that was reset serves again.
- A laptop SSD whose firmware left Memory Space clear answers CAP and CSTS
  (not all ones) once the Command write sets it.
- On a machine with an Optane memory module beside the SSD, the console lists
  both controllers and the SSD is the one served.
- A DRAM-less SSD (PM991, SN530, BC711) logs `host memory buffer given,
  pages N` and is served; a drive that refuses it logs `refused` and is served
  without one; a drive that never answers costs one attempt, after which
  `later attempts ask for neither` and the drive is served as before.
- With the SATA mode of the firmware on Intel RST "RAID On", the AHCI driver logs
  `Intel RST hides N NVMe drive(s)` and this driver finds no controller.
- A 4096-byte-LBA namespace mounts through the kernel client: capacity in
  512-byte sectors is eight times the LBA count, and the store reads and
  writes round trip.

## Verification

- Build: `make -B nonos-mk-driver-nvme`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: NVMe must not import kernel driver or memory internals;
  it must use `MkMmioMap`, `MkIrqBind`, and `MkDmaMap`.
- Broker check: setup rollback must unbind IRQ, unmap MMIO and release the
  device claim on failure; the release drains every DMA grant, which the
  driver never unmaps itself.
- Proofs: `(cd userland/nvme_proofs && cargo test --release)`.
- Handbook: [drivers](../../../docs/drivers/README.md),
  [storage](../../../docs/drivers/storage/README.md).
- Documentation check: the static gate requires this README and its contract,
  authority, lifecycle, failure model, release evidence, and verification sections.
