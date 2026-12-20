# nonos_foreign_fs

Readers for the file systems of drives NONOS did not format. FAT12, FAT16
and FAT32 can be read now: directories with their long names, and file
bytes at any offset. It is a pure library over a sector source the caller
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
- A path lookup ignores case, as FAT does. A read stops at the file size,
  and a chain shorter than the size is corruption
  ([`src/fat/chain.rs:58-87`](src/fat/chain.rs#L58-L87 "read_file")).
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
- `tests/fat_damage.rs`: a looping chain, impossible boot sectors and a
  drive shorter than its volume are each refused by name. 2,100 images
  with bytes flipped at random over the boot sector, tables and
  directories are all mounted and read without a panic.

## Limits

- Read only. Writing FAT, exFAT, ext4 and NTFS are later units.
- The volume must start at sector 0 of the source it is given. Finding
  the partition is left to the caller until a partition reader lands.
- A short name keeps ASCII only; any other byte of an 8.3 name reads as
  U+FFFD. Names past ASCII arrive in their long name.

## Check it yourself

```sh
cd userland/nonos_foreign_fs
cargo +nightly-2026-01-16 test
cd testimages && sh make_fat.sh   # remakes the images
```
