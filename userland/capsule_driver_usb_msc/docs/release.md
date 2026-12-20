# capsule_driver_usb_msc: wire, operation and release

The wire format, state ownership, operating rules, release target and
evidence, checklists and verification.

## Wire format

Requests use the `NUMS` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte signed status word.

`OP_PROBE_CONFIG` returns a 32-bit binding count followed by 8-byte binding
records:

```text
interface, bulk_in, bulk_out, pad, max_packet_in_le16, max_packet_out_le16
```

CBW replies are the USB BOT 31-byte command block wrapper. CSW inputs are the
USB BOT 13-byte command status wrapper. READ(10) and WRITE(10) request bodies
are:

```text
lba_le32, block_count_le16
```

## State ownership

`driver.usb_msc0` owns only class-local state: endpoint bindings, BOT tag
generation, CSW pass/fail counters, phase-error counters, and residue totals.
`driver.xhci0` owns USB device slots, endpoint contexts, transfer rings, and
bulk scheduling. Storage capsules own block device registration, filesystems,
encryption, cache policy, and mount lifecycle.

## Operating rules

- Keep endpoint scheduling and all USB transfer mechanics in `driver.xhci0`.
- Keep filesystems, partitions, mount policy, and encryption above this driver.
- Do not add MMIO, PIO, IRQ, DMA, or device-enumeration authority here.
- Do not persist product strings, serial numbers, descriptors, or block data.
- Do not accept unbounded reads or writes; callers must provide bounded counts.

## Release target

The intended runtime chain is:

```text
driver.xhci0 -> driver.usb_msc0 -> block service -> filesystem capsules
```

The release target is a USB stick on QEMU xHCI carrying the NONOS store or disk
plan, chosen by the block layer of the kernel and read and written through here.

## Release evidence

Build evidence covers the signed capsule ELF, endpoint contract, descriptor
parser, BOT/SCSI framing, and architecture gates. Runtime release evidence
requires a QEMU `qemu-xhci` boot with a USB storage device, descriptor
classification on serial, successful INQUIRY and READ CAPACITY(10), and a
bounded READ(10) transfer through the xHCI bulk-transfer service.

## Release checklist

- Capsule builds with zero warnings.
- Static gates confirm README, capability boundary, matrix row, and endpoint.
- Kernel profile `microkernel-driver-usb-msc` resolves with the signed capsule.
- Descriptor parser rejects malformed record lengths and missing bulk endpoints.
- CBW builders emit fixed-length, bounded BOT command wrappers.
- CSW validator rejects bad signatures, bad status values, and tag drift.
- QEMU xHCI USB storage validation passes INQUIRY, capacity, and bounded read.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- A stick plugged in at boot is found inside the ten second window; with none the block layer is told "no device".
- A slow medium passes TEST UNIT READY within its 30 s.
- Read, write and flush round-trip data; a stalled endpoint recovers.

## Verification

- Build: `make -B nonos-mk-driver-usb-msc`
- Kernel profile: `cargo check --no-default-features --features
  microkernel-driver-usb-msc`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Runtime proof target: QEMU xHCI USB storage probe with INQUIRY, capacity, and
  one bounded read.
- Proofs: `(cd userland/usb_msc_proofs && cargo test --release)`.
- Handbook: [drivers](../../../docs/drivers/README.md),
  [storage](../../../docs/drivers/storage/README.md).
