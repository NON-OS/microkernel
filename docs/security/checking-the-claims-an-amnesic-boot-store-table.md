# Checking the security claims yourself: the store table check

This page covers `tools/nonos-amnesic-check`, which compares the package store table of a disk image before and after an amnesic boot.

`tools/nonos-amnesic-check` reads the [package
store](../overview/glossary-linux-personality.md#package-store) table of a raw
disk image: the `NONOSTR1` container at LBA 256, one row per entry with name,
offset, length and digest (`STORE_LBA` and `rows`,
`tools/nonos-amnesic-check:28-48`). `--record FILE` saves the rows before a
boot. `--against FILE` compares after it, names every row the boot added or
changed, and exits 1 when there is one (`added`,
`tools/nonos-amnesic-check:62-71`).

The tool reads at most 64 rows and stops with `<image>: <n> entries, above 64`
when the table holds more (`MAX`, `tools/nonos-amnesic-check:29-40`). The store
format allows 512, and the comment beside that limit puts the image store at
some 220 entries (`MAX_ENTRIES`,
[`userland/nonos_disk_map/src/container.rs:41-47`](../../userland/nonos_disk_map/src/container.rs#L41-L47 "MAX_ENTRIES")). The QEMU disk packs the Linux
userland: 19 programs at four files each, 76 rows before Perl and Tcl
library files (`LINUX_USERLAND_STORE_ENTRIES`,
[`userland/linux_userland/Userland.mk:138-141`](../../userland/linux_userland/Userland.mk#L138-L141 "LINUX_USERLAND_STORE_ENTRIES"),
`userland/linux_userland/Userland.mk:153-181`), so by the code the check stops
at its first command on that disk. A scratch store of 70 rows gave exactly that
error here.

The QEMU boots use `target/qemu-virtio-blk.img`, with the store packed at LBA
256 (`QEMU_BLK_STORE_STAMP`, [`mk/40-boot-disk.mk:189-190`](../../mk/40-boot-disk.mk#L189-L190 "QEMU_BLK_STORE_STAMP")). The intended use: boot once
so make packs the disk, record it, boot again, stop QEMU, compare.

```sh
python3 tools/nonos-amnesic-check target/qemu-virtio-blk.img --record target/amnesic-before.txt
make nonos-mk-run-serial-log
python3 tools/nonos-amnesic-check target/qemu-virtio-blk.img --against target/amnesic-before.txt
```

Not tested in this release.

A pass ends with `[amnesic] 0 rows added or changed, <n> in all` and exits 0. A
failure first prints `[amnesic] the boot left <name> on disk` for each row. A
disk with no store gives `no NONOSTR1 container at LBA 256` and exit 1. The pass
line and the no-store error both showed on scratch images here. The tool reads
the table, not the data behind it: a write that leaves every row as it was is
not seen, and a row the boot removed is not reported. No make target, workflow
or flake check runs it.
