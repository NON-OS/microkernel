# nonos-install-mac: the partition build

This page covers how the installer lays out the partition build on the Mac
disk.

## The partition build

`partition` ([`flow_partition.rs`](../../../tools/nonos-install-mac/src/flow_partition.rs#L23 "partition")) shrinks the macOS container with `diskutil
apfs resizeContainer` and adds four raw GPT partitions after it: the boot
area, the store, the plan and the data area ([`AREAS`](../../../tools/nonos-install-mac/src/area.rs#L21 "AREAS")). The last
three carry the types the kernel finds them by on any NONOS disk
([`places.rs:23`](../../../src/hardware/block_device/gpt/places.rs#L23 "NONOS_STORE")). The sizes are fixed ([`size`](../../../tools/nonos-install-mac/src/area.rs#L39 "size")), never taken
from the command line. It refuses without a backup completed today or
yesterday by the local time of the Mac, with less than 60 GB left free, when the
record already names a store ([`flow_partition.rs:33`](../../../tools/nonos-install-mac/src/flow_partition.rs#L33 "ShrunkAlready")), or beside a NONOS-type
partition no record names ([`flow_partition.rs:71`](../../../tools/nonos-install-mac/src/flow_partition.rs#L71 "NONOS")). It also refuses when macOS runs from anything but the internal
storage (`Internal`, not `RemovableMediaOrExternalDevice`, in `diskutil
info /`, [`apfs.rs:128`](../../../tools/nonos-install-mac/src/apfs.rs#L128 "internal")), and while any volume of the macOS container is locked or FileVault
is being turned on or off in it (`Locked`, `CryptoMigrationOn` in `diskutil
apfs list`, [`apfs.rs:84`](../../../tools/nonos-install-mac/src/apfs.rs#L84 "Locked")). FileVault on and finished, as on the recorded M5, is allowed.
It changes only the layout of Apple ([`layout.rs`](../../../tools/nonos-install-mac/src/layout.rs#L20 "not_apple")): the disk of the store holds
the iSC container, the macOS container and the Recovery container in that
order and nothing else, and the macOS container lives on that one store and
spans all of it. The partitions of another system, a container that does not fill
its store, or one on several stores are refused before anything changes. Free
space between two partitions is not looked for.
A partition it adds is looked for only on the disk of the store itself, and more
than one new partition of the type there stops the run.

Before it writes anything it also asks the Mac ([`preflight.rs`](../../../tools/nonos-install-mac/src/preflight.rs#L27 "check")): `pmset -g
batt` must say `Now drawing from 'AC Power'`, so a flat battery cannot stop
a resize halfway; `tmutil status` must say `Running = 0;`, so no backup is
being written while the container shrinks; and each volume `Locked` and
`CryptoMigrationOn` must be present, a missing key counting as locked
([`apfs.rs:86`](../../../tools/nonos-install-mac/src/apfs.rs#L86 "crypto_said")). Last,
the store is read again by its GPT UUID and must still have the device name
and size the resize is given. The store GPT UUID and size are recorded before the shrink, and
each area as soon as it exists. After any stop it reads the disk again and
records every NONOS-type partition on the store disk
([`settle`](../../../tools/nonos-install-mac/src/flow_areas.rs#L39 "settle")).

The uninstall half ([`flow_unpartition.rs`](../../../tools/nonos-install-mac/src/flow_unpartition.rs#L57 "remove_partitions")) reads the partition list again
before each erase, finds each area by its GPT UUID, and erases only while
the recorded areas follow the store directly with nothing between. A run
of `partition` cut off between adding an area and recording it leaves an
area no line names; with the store on record, the areas directly after it,
in the order they are added, can only be that run, so uninstall takes each into the empty slot of the record
and removes it ([`flow_unrecorded.rs`](../../../tools/nonos-install-mac/src/flow_unrecorded.rs#L18 "adopt_unrecorded")). A partition of the type anywhere
else is never taken.
`diskutil` renumbers slices on every add and erase, so a device name read
earlier is never used. It then grows the store back and compares its size
with the size recorded before the shrink.
