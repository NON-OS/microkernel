# nonos_foreign_fs

Readers for the file systems of drives NONOS did not format. Three things
can be read now: the partition table of a drive (MBR or GPT), FAT12, FAT16
and FAT32 volumes, and exFAT volumes. For a volume that means directories
with their long names, and file bytes at any offset. It is a pure library over a sector source the caller
supplies (`Sectors`), with no capability and no device of its own.

## How it works

- `Fat::mount` reads sector 0 and turns the boot sector into byte offsets.
  The width comes from the count of data clusters, as the FAT
  specification says, not from the label text. A boot sector whose fields
  do not add up is refused
  ([`src/fat/boot.rs:57-125`](src/fat/boot.rs#L57-L125 "parse")).
- A cluster chain is followed only as far as its caller can use: a file to
  its size, a directory to the 65,536 entries FAT allows. A cluster met
  twice is a loop, and it is refused
  ([`src/fat/chain.rs:33-54`](src/fat/chain.rs#L33-L54 "chain")).
- Long-name pieces are kept until the short entry they belong to. Pieces
  out of order, short of their count, or carrying another checksum are
  dropped, and the short name stands
  ([`src/fat/dirent.rs:86-111`](src/fat/dirent.rs#L86-L111 "step")).
- `partitions` reads an MBR, or the GPT a protective MBR points to. A GPT
  header and its entry array must each match their CRC-32; a primary that
  fails gives way to the backup header at the last sector, as firmware
  does. A sector 0 whose entries do not look like a table means no table,
  since a FAT volume formatted whole also ends in 0x55AA
  ([`src/part/mod.rs:53-64`](src/part/mod.rs#L53-L64 "partitions"),
  [`src/part/gpt.rs:48-95`](src/part/gpt.rs#L48-L95 "table")). A
  `Window` then serves one partition as a source of its own and reads
  nothing past its end.
- A path lookup ignores case, as FAT does. A read stops at the file size,
  and a chain shorter than the size is corruption
  ([`src/fat/chain.rs:58-87`](src/fat/chain.rs#L58-L87 "read_file")).
- `ExFat::mount` matches the boot checksum sector against sectors 0 to
  10 before it trusts a field
  ([`src/exfat/boot.rs:43-92`](src/exfat/boot.rs#L43-L92 "read")). A
  directory is a list of entry sets (File, Stream, File Name). A set whose
  checksum fails, or whose parts do not add up, is passed over whole, as
  Linux passes it over
  ([`src/exfat/entry.rs:51-82`](src/exfat/entry.rs#L51-L82 "set")). A
  stream marked as one run is read without the table; any other stream
  follows its chain only as far as its valid length needs
  ([`src/exfat/chain.rs:33-80`](src/exfat/chain.rs#L33-L80 "clusters")).
  Bytes past the valid length read as zero.
- Every byte from the drive is untrusted: a damaged volume comes back as
  an `FsError`, and nothing is read past the end of the drive
  ([`src/dev.rs:46-70`](src/dev.rs#L46-L70 "read_at")).

## Tests

The images in `testimages/` were made by `mkfs.vfat` (dosfstools 4) and
mtools 4 with `make_fat.sh`. There is one image per FAT width, each holding
the same tree (`tree.py`): long and non-ASCII names, nested directories, a
directory larger than one cluster, an empty file, and a file whose chain is
not one run. The script checks that last point with `mshowfat`. Each image
is stored as its non-zero sectors (`sparse.py`), which keeps a 40 MiB
volume to about 85 KiB.

- `tests/fat_read.rs`: each image mounts as the width mkfs made, and every
  file reads back byte for byte, at any offset. Listings hold the names
  mtools wrote and no deleted one. Lookups ignore case, and a wrong path
  earns its own error.
- `tests/part.rs` and `tests/part_damage.rs`: drives partitioned by
  sfdisk and sgdisk (`make_part.sh`), an MBR with one FAT32 partition and
  a GPT with a FAT16 and a FAT12 one. Each partition is mounted through its
  window and its files read back. A broken primary GPT is read from its
  backup, and one broken twice is refused. 4,000 tables with bytes flipped
  at random give only extents that lie on the drive.
- `tests/exfat_read.rs`: the same tree on an exFAT image formatted by
  mkfs.exfat (exfatprogs 1.2) and filled through exfat-fuse 1.4
  (`make_exfat.sh`, which needs root, a loop device and `/dev/fuse`), read
  back as the FAT images are.
- `tests/exfat_damage.rs` and `tests/exfat_flips.rs`: a changed boot
  sector, a set with a broken checksum, a lowered valid length, a one-run
  stream with its table entries cleared, and a looping chain. The same
  one-run test shows frag.bin is not one run, so the gap is really there.
  2,000 images with bytes flipped at random are read without a panic.
- `tests/fat_damage.rs`: a looping chain, impossible boot sectors and a
  drive shorter than its volume are each refused by name. 2,100 images
  with bytes flipped at random over the boot sector, tables and
  directories are all mounted and read without a panic.

## Limits

- Read only. Writing FAT and exFAT, and ext4 and NTFS at all, are later
  units.
- exFAT names are compared in Unicode lower case, not through the up-case
  table of the volume; the two agree on every name in the tests.
- Extended MBR partitions are not followed; GPT and the four primary
  entries are.
- A short name keeps ASCII only; any other byte of an 8.3 name reads as
  U+FFFD. Names past ASCII arrive in their long name.

## Check it yourself

```sh
cd userland/nonos_foreign_fs
cargo +nightly-2026-01-16 test
cd testimages && sh make_fat.sh && sh make_part.sh   # remakes the images
sudo sh make_exfat.sh                              # root, loop and FUSE
```
