# capsule_driver_virtio_scsi: runtime and release

How the driver starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

Claim, command bits, the capability walk, the three regions, the DMA grant.
The handshake: reset, ACKNOWLEDGE, DRIVER, VERSION_1 (and ACCESS_PLATFORM
when offered) with no device feature, FEATURES_OK, the CDB and sense sizes
set to 32 and 96 and read back, the request queue (2) at up to 16 entries,
DRIVER_OK; the control and event queues stay off. `max_sectors` bounds the
buffer when it is smaller. Then every target from 0 to `max_target`: REPORT
LUNS on LUN 0 (no target answers BAD_TARGET and costs that one request),
each LUN it lists up to `max_lun` probed with INQUIRY, the serial page,
TEST UNIT READY, READ CAPACITY and MODE SENSE (`nonos_scsi`). An adapter
with nothing on it is given back and the driver leaves.

One request at a time: the header (LUN, a fresh id, simple task, the CDB
padded to 32 bytes), the chain built with everything the device reads
first, the doorbell, then the wait: 64 looks a yield apart, then a
millisecond between looks, up to 30 s.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last. BAD_TARGET ends a command as no target; RESET, ABORTED,
BUSY and TRANSPORT_FAILURE are tried again (four sends at most, with unit
attentions and BUSY status under the same rule); any other response fails
it. A request the device never returns resets it, which stops its use of
the ring, and brings it back on a fresh ring; one that does not come back
is given up on and every later request answers -5.

## Current implemented surface

- Up to 16 units: disks of 512 to 4096-byte blocks, READ/WRITE (10) and
  (16), SYNCHRONIZE CACHE (10) and (16); CD/DVD drives read-only with their
  disc tracked.

## Wire format

The block wire header and the ops as `nonos_scsi_serve/src/wire` defines
them (the same items as `nonos_blk_wire`); the virtio-scsi request and
response as virtio 1.2, 5.6.6 lays them out ([`src/constants/scsi.rs`](../src/constants/scsi.rs)).

## State ownership

The capsule owns the adapter, the ring and the buffer. The kernel block
layer owns what is read and written, and when.

## Operating rules

- One request out at a time; nothing is sent to a device that did not come
  back.
- Never take a device feature: no hot plug, no events, no protection
  information.
- Never log a serial number.

## Release target

Disks and CD drives on QEMU `virtio-scsi-pci` (`-device virtio-scsi-pci
-device scsi-hd,drive=...`), read and written through the block layer.

## Release evidence

`virtio_scsi_proofs` runs the shipping source, the handshake and request
queue included, and `nonos_scsi_serve` against a virtio-scsi model: the
transport proofs' common configuration, the device configuration and a
request queue answered from `nonos_scsi` simulated logical units. The
handshake order and every refusal, the scan order across targets and LUNs,
the LUN field, the chain shapes, reads and writes byte for byte, geometry
of disks and of a CD drive with and without a disc, identify, flush, every
response code, sense and residuals, a request never returned and the
device brought back, the device given up on, every malformed request and
the tests of the medium rule. `nonos_scsi` hold the commands, the sense
verdicts and the probe. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_virtio_scsi` keys).
- `virtio_scsi_proofs` and `nonos_scsi` tests pass.
- The block layer row of the kernel for `driver.virtio_scsi0` (the maintainers').
- QEMU with `virtio-scsi-pci` and a `scsi-hd` installs to and boots from it.
