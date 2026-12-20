# nonos-install-mac: the partition build

This page covers how the installer lays out the partition build on the Mac
disk.

## The partition build

`partition` (`flow_partition.rs`) shrinks the macOS container with `diskutil
apfs resizeContainer` and adds two raw GPT partitions after it: the boot
area, 4 GiB, and the data area, 128 GiB (`BOOT_SIZE` and `DATA_SIZE` in
`disks.rs`). Both sizes are fixed; neither is taken from the command line.
It refuses without a backup completed today or
yesterday by the local time of the Mac, with less than 60 GB left free, when the
record already names a store, or beside a NONOS-type partition no record
names. It also refuses when macOS runs from anything but the internal
storage (`Internal`, not `RemovableMediaOrExternalDevice`, in `diskutil
info /`), and while any volume of the macOS container is locked or FileVault
is being turned on or off in it (`Locked`, `CryptoMigrationOn` in `diskutil
apfs list`). FileVault on and finished, as on the recorded M5, is allowed.
It changes only the layout of Apple (`layout.rs`): the disk of the store holds
the iSC container, the macOS container and the Recovery container in that
order and nothing else, and the macOS container lives on that one store and
spans all of it. The partitions of Another system, space already carved out, or
a container on several stores are refused before anything changes.
A partition it adds is looked for only on the disk of the store itself, and more
than one new partition of the type there stops the run.

Before it writes anything it also asks the Mac (`preflight.rs`): `pmset -g
batt` must say `Now drawing from 'AC Power'`, so a flat battery cannot stop
a resize halfway; `tmutil status` must say `Running = 0;`, so no backup is
being written while the container shrinks; and each volume `Locked` and
`CryptoMigrationOn` must be present, a missing key counting as locked. Last,
the store is read again by its GPT UUID and must still have the device name
and size the resize is given. The store GPT UUID and size are recorded before the shrink, and
each area as soon as it exists. After any stop it reads the disk again and
records every NONOS-type partition on the store disk (`flow_areas.rs`,
`settle`).

The half of Uninstall (`flow_unpartition.rs`) reads the partition list again
before each erase, finds each area by its GPT UUID, and erases only while
the recorded areas follow the store directly with nothing between. A run
of `partition` cut off between adding an area and recording it leaves an
area no line names; with the store on record, a boot-type partition
directly after the store and a data-type one directly after that can only
be that run, so uninstall takes each into the empty slot of the record
and removes it (`flow_unrecorded.rs`). A partition of the type anywhere
else is never taken.
`diskutil` renumbers slices on every add and erase, so a device name read
earlier is never used. It then grows the store back and compares its size
with the size recorded before the shrink.
