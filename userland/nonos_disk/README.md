# nonos_disk

The disk writer for the NONOS installer: a whole NONOS disk, written sector by
sector through a `BlockSink`. The installer capsule (`capsule_install`), the
install tool (`tool_install`) and `nonos_blk_client` use it. It is a library,
not a capsule, and holds no capability.

## The disk it writes

```text
  0 .. 34             protective MBR, primary GPT
  256 .. 245760       NONOS-STORE  the package store
  245760 .. 262144    NONOS-PLAN   the disk plan, then the key header
  262144 .. E         NONOS-DATA   the data volume the plan names
  E .. end - 33       NONOS-ESP    bootloader, kernel image, boot.cfg
```

The kernel reads the store, the plan and the key header at fixed sectors
(`nonos_disk_map`), so they stay there and the GPT names them as partitions;
the ESP goes last. The ESP is at least 1 GiB (`ESP_SECTORS`), and a disk
smaller than `MIN_DISK_SECTORS` is refused.

## What is here

| Module | What it does |
|---|---|
| `layout` | `Layout::plan`: the extents above for a disk of a given size |
| `gpt`, `guid` | protective MBR, GPT header and entries, the NONOS partition GUIDs; `written_by_nonos` recognises an earlier NONOS disk |
| `fat32` | the ESP: geometry, boot sector and FSInfo, the FAT, directory entries with long names |
| `image` | `NonosImage`: what goes on the ESP |
| `store` | `StoreBuilder`: the package store in `nonos_disk_map` container format |
| `carry` | `gather`: what an install carries from the running system into the new store: first-boot setup answers and the signed programs under `/capsules/` and `/linux/` |
| `plan_sector` | the disk plan naming the data volume; the key header is cleared so the first boot keys the volume with the TPM, and the header ring of the volume is zeroed so that boot formats it |
| `session`, `writer` | `install` and `verify`: write every run, read it back, and report a `Receipt`; `update` writes the ESP and the store alone over an installed disk |
| `install` | `plan_install` and `Install`, what both installers drive: the tools gate at the plan and at the copy, the copy of the tools partition before the store and the table, and the disk checked before every write (adr/0024) |
| `keep` | `read_installed`: whether an update keeps the data of an installed disk, from its table, plan and key header; `DiskAnswers`: setup answers out of the store of that disk |
| `boot_media` | `is_boot_media`: whether a disk is the medium this machine booted from, by its ESP GUID, an MBR signature, or the loader file |
| `describe` | the rows the installer shows for what will be written, or kept and written |
| `remove` | `remove`: clear both tables, the head of the ESP, the store header, the plan and key header, the data volume header ring and the list of a tools partition of a disk whose table holds the installer partitions and nothing else, primary table last; any other disk is refused unwritten |

A `BlockSink` takes `(lba, bytes)` in whole 512-byte sectors: a block driver in
the installers (`nonos_blk_client::DeviceSink`), memory in the host tests, so
the disk the tests read is the disk that gets written.

## Tests

`tests/` holds 174 `#[test]` functions on 2026-12-23, one property per file: the GPT is valid
for firmware, the ESP reads back by the FAT specification and through
`mtools`, every write is whole sectors, the layout fits every disk size, the
kernel takes what is written, vfs loads the store, verify catches corruption,
the tools partition type is the one the image build writes, and boot-media detection answers any disk without a panic. The `an_update_*`
files hold an update to the key header, the layout, the plan and the table it
leaves, and show it writes nothing outside the ESP and the store, can be
stopped and run again, and carries the answers of the disk. The `a_removal_*`
files show a removal clears only its runs and leaves a disk that installs
again, refuses a Windows, blank, shared or damaged disk unwritten, and can be
stopped at any write and run again. The installs with a tools partition
copy it before the store and the table, go on without it on any refusal,
end before the table on a failed copy, and write nothing to a disk swapped
in at any write. Run `cargo test` in this directory.

See [storage](../../docs/drivers/storage/README.md) and
[installer](../../docs/install/install-to-disk.md).
