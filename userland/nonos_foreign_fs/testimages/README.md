# Test images

The drives the tests of `nonos_foreign_fs` read, made by the Linux tools
with the scripts beside this page. Each is kept as its non-zero 512-byte
sectors, a sector of one repeated byte (the 0xFF of an NTFS log) as that
byte alone ([`sparse.py`](sparse.py)), and `tests/common/sparse.rs`
rebuilds it.

## What they hold and which test reads them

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
- `tests/look.rs`: each image is named with its format and the label its tool wrote; the partitioned drives give their first volume, and FAT's "NO NAME" reads as none. A blank drive and one of noise are `Unknown`, a FAT boot sector with no FATs is `Unreadable`, and looking writes nothing.
- `tests/hostile.rs`: 40 drives made from these images to mislead a reader: an MBR or GPT whose partitions or entry array run past the drive or are sized past anything, FAT and exFAT boot regions sized past the drive, roots and folders whose chains loop or leave the cluster heap, files larger than their chains, and drives cut short. Each one damaged where the look reads is `Unreadable` at the look; one damaged in a folder or a file deeper down opens, and that folder or file refuses. None panics, asks for a sector past the end or reads on. `nonos_drives` shows the first kind as "This drive can't be read" (its `tests/unreadable.rs`), and the 34 not cut short are fuzz inputs in `fuzz/corpus/volumes/`.
- `tests/exfat_read.rs`: the same tree on an exFAT image formatted by
  mkfs.exfat (exfatprogs 1.2) and filled through exfat-fuse 1.4
  (`make_exfat.sh`, which needs root, a loop device and `/dev/fuse`), read
  back as the FAT images are.
- `tests/exfat_damage.rs` and `tests/exfat_flips.rs`: a changed boot
  sector, a set with a broken checksum, a lowered valid length, a one-run
  stream with its table entries cleared, and a looping chain. The same
  one-run test shows frag.bin is not one run, so the gap is really there.
  2,000 images with bytes flipped at random are read without a panic.
- `tests/ext4_read.rs`: ext4 images with 1 KiB and 4 KiB blocks made by
  mke2fs and debugfs (e2fsprogs 1.47, `make_ext4.sh`, no root needed),
  holding the same tree. Besides it they hold a directory of 120 names
  that e2fsck indexes as an htree, and a file written into 40 holes, so
  its extent tree has a second level. The script checks both. Every byte
  reads back at any offset.
- `tests/ext4_damage.rs` and `tests/ext4_flips.rs`: an unknown or
  unfollowed feature, a broken extent node, a wrong depth and an overrun
  directory record are each refused by name. 2,000 images with bytes
  flipped at random over the sectors that hold anything are read without
  a panic, and the test asserts that most of them still mount.
- `tests/ntfs_read.rs`: the same tree on an NTFS image formatted by
  mkntfs and filled through ntfs-3g 2022.10 (`make_ntfs.sh`, which needs
  root, a loop device and `/dev/fuse`), read back as the others are. Small
  files are resident in their records and larger ones run along clusters.
- `tests/ntfs_damage.rs` and `tests/ntfs_flips.rs`: the index of `many/`
  is shown to need index records beside its root. A torn record, a stream
  marked compressed or encrypted, and a boot sector that puts the MFT off
  the volume are each refused by name. 2,000 images with bytes flipped at
  random over the sectors that hold anything are read without a panic, and
  most still mount.
- `tests/fat_write.rs`: new and replaced files, directories made, grown
  past one cluster and removed, a full fixed root, and every refusal by
  name, on all three FAT images. After each the volume checks clean
  (`tests/common/fat_check.rs`). The same writes passed fsck.fat 4.2 and
  read back through mtools 4.0.43 on 2026-12-20.
- `tests/fat_write_cut.rs`: a replace and a new file cut at every write,
  keeping a prefix of the writes or a random part of those after the last
  flush. Each cut mounts, checks clean but for clusters no entry names, and
  holds the file as it was or as written.
- `tests/exfat_write.rs` and `tests/exfat_write_cut.rs`: the same writes
  and cuts on the exFAT image, checked by `tests/common/exfat_check.rs`
  (every cluster a stream holds marked in the bitmap, none in two
  streams). The same writes passed fsck.exfat (exfatprogs 1.2.2) and read
  back through exfat-fuse 1.4 on 2026-12-20. Each set is written whole,
  since a set written slot by slot could be cut in half.
- `tests/ext4_write.rs`, `tests/ext4_write_refuse.rs` and
  `tests/ext4_write_cut.rs`: files new and
  replaced, one fragmented into an extent leaf, directories made, grown
  and removed, each read back past every checksum; every cut of five
  writes holds the path as it was or as written. The same writes passed
  e2fsck -fn (e2fsprogs 1.47.0) on 2026-12-20.
- `tests/exfat_upcase.rs`: the up-case table mkfs.exfat wrote swapped
  for one that gives ü no upper case, so a lookup tells ü from Ü; a table
  that fails its checksum leaves lookups in lower case and refuses writes.
- `tests/exfat_write_sector.rs`: 150 names of 3 to 16 slots written and
  some removed; every live set lies inside one sector. The image passed
  fsck.exfat (exfatprogs 1.2.2) on 2026-12-20.
- `tests/ext4_csum.rs`: a changed superblock, group descriptor, inode,
  directory name and extent pointer, each a structure the reader would take
  as sound, refused by its checksum; and a volume with the feature cleared
  read without checks.
- `tests/fat_damage.rs`: a looping chain, impossible boot sectors and a
  drive shorter than its volume are each refused by name. 2,100 images
  with bytes flipped at random over the boot sector, tables and
  directories are all mounted and read without a panic.

## Check it yourself

```sh
sh make_fat.sh && sh make_part.sh && sh make_ext4.sh
sudo sh make_exfat.sh && sudo sh make_ntfs.sh   # root, a loop device, /dev/fuse
cd .. && cargo +nightly-2026-01-16 test
```
