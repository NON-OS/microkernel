# ADR 0024, install: the installers and the tools partition

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
The installers part of T6c in the
[plan](0024-toolchains-in-a-verified-region-plan.md): built and tested on
the host; the booted install with a tools stick has not run yet.

## What both installers do

The window and the command line drive one stepper,
[`step.rs:34`](../userland/nonos_disk/src/install/step.rs#L34 "pub fn step"),
over the plan of
[`planned.rs:63`](../userland/nonos_disk/src/install/planned.rs#L63 "pub fn plan_install").
No decision is made in the installers themselves.

1. At the plan the tools gate is asked
   ([copy](0024-toolchains-in-a-verified-region-copy.md#the-kernel-identity)).
   On a pass, and when the stick lists bundles that fit, the disk is laid
   out with the tools partition. A refusal, a stick that lists nothing, a
   listing that fails or a disk too small for the partition is a plan
   without one, and the install goes on.
2. The session writes the wipe, the ESP, the zeroed list, ring and key
   header, then holds before the store: no write from the store on goes
   down while the partition is neither copied nor dropped
   ([`step.rs:79`](../userland/nonos_disk/src/session/step.rs#L79 "return Err(WriteError::ToolsUndecided)")).
   No disk a kernel takes by its store header is left by a copy that
   stops.
3. At the hold the gate is asked again
   ([`step_tools.rs:34`](../userland/nonos_disk/src/install/step_tools.rs#L34 "fn start_copy")).
   A pass runs the copy of the [copy](0024-toolchains-in-a-verified-region-copy.md)
   page; a refusal drops the partition and the table is the one a plan
   without tools writes from the same entropy
   ([`tools.rs:67`](../userland/nonos_disk/src/session/tools.rs#L67 "drop_tools")).
4. A copy that lands replaces the zeroed list in the read-back with the
   list it wrote
   ([`tools.rs:49`](../userland/nonos_disk/src/session/tools.rs#L49 "land_tools")).
   A copy that fails ends the install: no store, no plan, no table.
5. The store, the plan and the table, then the read-back of every sector.

An update rewrites the toolchains of a disk with a tools partition, or
clears their list, before its first other write, and says which
([update](0024-toolchains-in-a-verified-region-update.md)).

## The disk under the install

A removable disk can be pulled and another put in its place while the
install runs. The install checks the disk before every write.

| Until | Checked against |
|---|---|
| the first write | the print the scan took: BLAKE3 over the MBR and primary GPT, 64 KiB past them, the plan and key sectors and the backup GPT ([`print.rs:38`](../userland/nonos_disk/src/install/print.rs#L38 "pub fn fingerprint")), read again at the plan of an install and before that write |
| the first table write | the marker the wipe writes over sector 0: the disk GUID of this install, no boot signature ([`marker.rs:28`](../userland/nonos_disk/src/session/marker.rs#L28 "pub fn marker")) |
| the end | the marker until the protective MBR covers it, the first sector of each GPT array with the partition GUIDs, and both headers with the disk GUID: two or more from the first table write on |

The check runs inside the sink the session and the copy write through
([`watched.rs:34`](../userland/nonos_disk/src/install/watched.rs#L34 "fn write_at")),
so the clear of the list after a failed copy is checked too. A write that
would cover every sector held is refused
([`witness_note.rs:28`](../userland/nonos_disk/src/install/witness_note.rs#L28 "would_blind")).
An update writes none of the print sectors, and checks the print before
each write. Every sector held reading differently is `TargetChanged`, and
every later step answers it; some of them alone is a disk that lost what
it was given, refused as a mismatch at that sector. With the marker the
only one held, a lost marker reads as a swap, and both installers word
the swap for either cause. A read that fails refuses the write with its
own error. After a failed step the disk is checked again, leaving out
the sectors held that the failed write covered, which may have landed,
and those that do not read, as on a smaller disk: every one left reading
differently is `TargetChanged`; none left, or some alone, keeps the
error. A failed write over the print, with nothing held, is not checked
again, as all it could be checked by is the print it may have covered:
the first write of an install. The read-back goes through the install
too
([`verify.rs:31`](../userland/nonos_disk/src/install/verify.rs#L31 "verify_step")),
so a disk swapped in after the last write is named a swap there. Both
installers then say that the disk is not the one chosen, and nothing was
written when that is so, rather than to install over it again.

Before the first write the installer also makes the scan checks again
([`target.rs:61`](../userland/nonos_blk_client/src/disks/target.rs#L61 "fn check_disk")):
the loader record, the in-use record, and the driver asked for the part
behind the same port, whose silence is its status and not another part
([`same_disk.rs:46`](../userland/nonos_blk_client/src/disks/same_disk.rs#L46 "pub fn same_part")).
Never after: asking the in-use record may choose a disk that carries NONOS
sectors, which the target does once the install has written them. The
gate at the copy asks it again only when the gate at the plan found a
kept disk, and the kernel keeps one disk a boot.

A stopped install leaves the marker on sector 0. Firmware reads no table
there, a scan calls the disk unknown, and an install writes over it.

## What is left

- Two disks that hold the same bytes in the print sectors, two blank
  disks among them, swapped before the first write.
- The SATA and NVMe drivers answer identify from what they read at
  bring-up, so a part swapped behind a live port keeps the old name, size
  and serial, and the word typed is the serial of the old part. A swap
  after the scan is told by the print; a swap before a scan, or before
  the rescan the window makes after a refused swap, is not: the row shows
  the old name over the new disk.
- The bytes of one write go down after one check, in as many driver
  requests as the driver needs; a flush is not checked, the read-back
  catches a lost write.
- The in-use record answers none for a kernel with no kept disk, a caller
  it does not answer, and a kept disk on the block wire alike; the scan
  check reads all three as no kept disk.
- A removal has no check of its own against a disk swapped in.
- A disk that loses the marker before the first table write reads as a
  swap; the swap text names that cause too.

## The booted check

Not run yet. A development image with development keys, booted in QEMU
from a stick that lists a bundle, installs to a blank virtio disk: the
serial log says the toolchains were copied and read back, the installed
disk boots, and its kernel serves the bundle.
