# ADR 0024, update: the tools partition under an update

Part of [ADR 0024](0024-toolchains-in-a-verified-region.md). Proposed.
Unit T6d of the [plan](0024-toolchains-in-a-verified-region-plan.md):
built and tested on the host; the booted update has not run yet.

## What an update does

An update keeps a tools partition where the table puts it
([`places.rs:46`](../userland/nonos_disk/src/keep/places.rs#L46 "data.end() == after_data")).
Before its first other write, the wipe of the ESP included, it settles
the list of that partition one of two ways
([`step.rs:78`](../userland/nonos_disk/src/session/step.rs#L78 "if self.tools_open && self.next >= self.tail_from")):

| Case | The list |
|---|---|
| the gate passes at the plan and at the copy, and the stick lists a region that fits the partition | rewritten: the [copy](0024-toolchains-in-a-verified-region-copy.md) of an install, into the kept partition |
| the gate refuses at the plan or at the copy, the stick lists nothing, its listing or a header fails, the region does not fit | cleared |
| the copy fails on what the stick served (EIO, EBADMSG, a root missed) | cleared, after the copy |
| the copy or the clear fails on the target | the update ends before the ESP, its first sector zeroed once more, best effort |

A cleared list is its first sector zeroed, flushed and read back
([`clear.rs:43`](../userland/nonos_disk/src/tools/clear.rs#L43 "pub(super) fn zero_head")),
then the update goes on and both installers say "the old ones cleared"
with the reason. So no bundle of an earlier release is served with the
kernel an update writes, even one whose root that kernel still holds. A
copy of the update starts the same way: the first sector alone, read back,
before any body byte; the first sector of the new list is written,
flushed and the whole list read back in one step
([`list.rs:49`](../userland/nonos_disk/src/tools/list.rs#L49 "pub(super) fn list_head")).
A failure where the first sector may hold a list, its clear or its own
write, zeroes it again
([`copy.rs:87`](../userland/nonos_disk/src/tools/copy.rs#L87 "Phase::Clear | Phase::ListHead")).
The list settled is read back with the rest of the update
([`finish.rs:33`](../userland/nonos_disk/src/session/finish.rs#L33 "written.extend(self.receipt_tail.take());")),
and the queue of the update is the one it has without a tools partition.

The plan is `plan_update`
([`planned_update.rs:30`](../userland/nonos_disk/src/install/planned_update.rs#L30 "pub fn plan_update")),
and an install starts only with a pairing it makes
([`decide.rs:29`](../userland/nonos_disk/src/install/decide.rs#L29 "pub(super) fn decide")).
An update is never laid out without its partition
([`tools.rs:68`](../userland/nonos_disk/src/session/tools.rs#L68 "if self.plan.keep || self.tools_hold().is_none() {")).
The blocking update of the host tests copies nothing and clears the list.

## No new partition on update

An update of a disk with no tools partition writes none and says so: a new
install adds one. A kept layout holds no free space for it: the data
partition runs to the tools partition or the ESP, and the ESP ends on the
last MiB before the backup table. Room could come only from the data
partition, whose size the disk plan holds, and a new entry rewrites both
tables. An update writes neither: it can be stopped anywhere because the
table, the plan, the key header and the data stay as they were.

## The disk under the update

Before its first write the update checks again that the disk reads as the
one planned (`read_installed`). Every write of the copy and of the clear
goes through the witness, as every write of the session does
([`watched.rs:34`](../userland/nonos_disk/src/install/watched.rs#L34 "fn write_at")):
the print of the scan is read again before each one, and a failure is
checked again against it.

## Stopped at any point

| Stopped | Boots | Served |
|---|---|---|
| before the zero first sector lands | the old kernel | as before |
| after it, before the first sector of a new list lands | the old kernel | nothing |
| after the copy, before the first session write | the old kernel | the new list, which an old kernel refuses whole unless its records name every bundle in it |
| in the session | nothing, until the update runs again (as before T6d) | as the row above |

A failure after the first tools write and before the list is settled
reads as "not settled; run the update again". Running it again repairs
every row. The host tests cut the update before each write, fail each
write, flush and read once, swap the disk before each write, and fail the
copy at each phase over an older region.

## Reviews

The design review accepted with conditions, each met here: the drop of an
install refused on an update and the list kept out of the queue, with the
writes of every update held to the tools partition, the store and the ESP;
the old constructor and its reason removed, and every pairing of plan and
region refused but those the plan functions make; the clear read back on
both paths; and a copy that fails on the stick no longer blocks the
update. Both diff reviews accepted, the first with conditions, met; they
are recorded in
[review](0024-toolchains-in-a-verified-region-review.md).

## Open

- Two installers updating one disk at once are not told apart: the print
  holds for both. A window installer left mid-copy while another finishes
  writes under the list of the other. The chunk check keeps what is served
  intact; a claim on the target by the block driver service would close it.
- A disk that refuses every write from some point, or drops writes while
  answering done, can keep the list it held when the update stopped: the
  old list under the old kernel, or a new one under the write of its first
  sector, over bundles that were read back. The ESP is not written then.
- A clone of the installed disk, byte for byte in the print, swapped in
  mid-update passes the witness, as for every update.
- The gate and the scan checks ask the in-use record before the first write
  while the target holds NONOS sectors, as an update did before T6d.
- A stick and a disk on one backend, two USB devices for one, always share
  the backend of the kept disk: such an update clears the list.
- An older stick, from before T6d, updates as it did: the list stays, and
  the chunk check refuses what its kernel does not hold.

## The booted check

Not run yet. A development image booted in QEMU from a USB stick that
lists a bundle updates a virtio disk installed with tools from an earlier
image. Then the same update is cut off by killing QEMU during the copy,
and the disk is booted again: the old kernel boots and serves nothing from
the partition; run again, the update says the toolchains were copied and
read back, and the updated disk serves the new bundles. The cut is timed
by the serial line `[INSTALL] toolchains copying: <bytes> B`, which the
installer prints as the copy starts, before an update writes the ESP
(userland/capsule_install/src/install/job/advance.rs:93).
