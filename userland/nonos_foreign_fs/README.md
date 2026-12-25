# nonos_foreign_fs

The file systems of drives NONOS did not format: MBR and GPT tables, and
FAT12, FAT16, FAT32, exFAT, ext4 and NTFS volumes, read as directories
with long names and file bytes, each named with its label. A pure library over a sector source the
caller supplies (`Sectors`), with no capability and no device of its own.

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
- `Fat::health` and `ExFat::health` read a volume through once for damage a
  reader passes by but a write would make worse: from the root, each
  directory once and each chain to its end, every cluster claimed once;
  on exFAT the allocation bitmap and the up-case table are claimed too,
  and a root without either is damaged. A folder that names itself, a
  folder it is in, or the root contains itself; a cluster claimed twice
  is space two entries share (or a chain that loops); a chain short of its
  size, into a free or bad cluster, or off the volume is cut short. Only
  reads; a volume of more than 8 Mi clusters, or more than 1 Mi entries,
  is left unchecked rather than read without end. `look` keeps what it
  found ([`src/check.rs`](src/check.rs),
  [`src/fat/check.rs`](src/fat/check.rs), [`src/exfat/check.rs`](src/exfat/check.rs)).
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
- `Ext4::mount` refuses a volume that needs a feature this reader does
  not follow (meta_bg, inline_data, encrypt, bigalloc, or any it does not
  know) rather than misread it
  ([`src/ext4/super_block.rs:50-113`](src/ext4/super_block.rs#L50-L113 "read")).
  A file is read along its extent tree. Every node is checked (magic,
  count, a depth one below its parent, blocks on the volume) and runs must
  not overlap. A tree may claim no more runs and nodes than twice the
  blocks of its file
  ([`src/ext4/extent.rs:50-106`](src/ext4/extent.rs#L50-L106 "runs")).
  A hole or an unwritten run reads as zero. With metadata_csum, every
  structure read must match its CRC32C. Directory blocks are read
  record by record. The htree index and the checksum tail are passed over
  as empty records, as a reader without the index does
  ([`src/ext4/dir.rs:39-58`](src/ext4/dir.rs#L39-L58 "names")). Names
  match exactly, since ext4 keeps case.
- `Ntfs::mount` finds the MFT from the boot sector, then every record
  through the run list of record 0. A record or index record has its
  update sequence applied, and a stride that does not carry the sequence
  number was torn, so the record is refused
  ([`src/ntfs/fixup.rs:25-45`](src/ntfs/fixup.rs#L25-L45 "apply")). A
  reference must match the sequence number of the record it names
  ([`src/ntfs/record.rs:53-71`](src/ntfs/record.rs#L53-L71 "read")). A
  directory is its `$I30` index: the root entries, then each index record
  below, read at most once
  ([`src/ntfs/index.rs:80-114`](src/ntfs/index.rs#L80-L114 "names")).
  DOS short names and system files are not listed. A compressed or
  encrypted stream, and a record with an attribute list, are refused by
  name ([`src/ntfs/data.rs:79-106`](src/ntfs/data.rs#L79-L106 "read")).
- FAT, exFAT and ext4 volumes are also written: a file whole, a directory
  made, an entry removed, in the order a cut can stand: the new bytes,
  their chain, the entry that names them, then the old chain freed
  ([`src/fat/write/ops.rs`](src/fat/write/ops.rs),
  [`src/exfat/write/ops.rs`](src/exfat/write/ops.rs),
  [`src/ext4/write/ops.rs`](src/ext4/write/ops.rs)). FAT keeps every
  table copy equal and gives a new name a unique `BASE~N.EXT` alias.
  exFAT marks its bitmap, hashes each name through the up-case table of
  the volume, and writes each sealed entry set in one piece. ext4 seals
  all it changes and moves extents to a leaf block past four runs. An
  ext4 directory record whose name does not fit inside it is refused as
  damage, and that block is not written
  ([`src/ext4/write/dirent.rs`](src/ext4/write/dirent.rs)).
- `look` says what a plugged-in drive holds before anything else reads it: the first volume of a format read here, with its label and extent, or `Unknown` when no partition holds one, or `Unreadable` with the error when one matched but did not read. A volume counts as read once its root directory lists, so one whose root loops is `Unreadable` at the look, not at the first folder opened. A drive with no volume read here whose MBR names a partition past its end is `Unreadable` too, as a damaged table, not an unknown one. It reads only ([`src/look.rs:89-112`](src/look.rs#L89-L112 "look"), [`src/part/mod.rs`](src/part/mod.rs)). A label is the one the formatting tool wrote, with padding cut; a blank one, FAT's "NO NAME", or one with a control byte is none ([`src/label.rs`](src/label.rs)).
- Every byte from the drive is untrusted: a damaged volume comes back as
  an `FsError`, and nothing is read past the end of the drive
  ([`src/dev.rs:46-70`](src/dev.rs#L46-L70 "read_at")).

## Tests

Each reader is tested on images made by the Linux tools, stored as their
non-zero sectors, then read back byte for byte, damaged where a reader
could be misled, and flipped at random. What each image holds and which
test reads it is in [`testimages/README.md`](testimages/README.md).
`tests/hostile.rs` reads 40 drives built to mislead a reader: tables and
volumes cut short, chains that loop, and fields sized past the drive,
with a checksum the change broke sealed again so the field is what is
met (`tests/common/hostile.rs`). Each is read through a source that
counts any read past the end and gives at most 100,000 reads, so a
reader that went round for ever is caught.

## Limits

- NTFS stays read only. Compressed or encrypted files and files that need
  an attribute list are refused; named streams are not read.
- exFAT: a new set of up to 16 slots is placed inside one sector and
  written whole. A longer one (a name past 210 units) can straddle two,
  and a cut between them leaves that file unreadable until a repair.
- A write takes the whole file and keeps no clock: new FAT and exFAT
  entries carry 1980-01-01, new ext4 inodes the epoch. FAT makes no
  8.3-only names: every new name has long entries beside its alias.
- ext4 refuses by name files in the ext2 and ext3 block map, inline data,
  meta_bg, encryption, bigalloc, any incompatible feature it does not
  know, and links, devices and pipes. Htree index checksums are not
  checked, and a journal is not replayed, so a drive pulled unmounted
  reads as its last checkpoint left it. Writes skip the journal and refuse
  an indexed directory, a rewrite of a file with holes and a file in more
  pieces than one extent block holds; a cut write can leave counts,
  claimed blocks or a bitmap checksum for e2fsck to set right.
- exFAT lookups fold names through the up-case table of the volume (in
  Unicode lower case when it fails its checksum, and nothing is written).
  Extended MBR partitions are not followed; 8.3 names keep ASCII only.

## Check it yourself

```sh
cd userland/nonos_foreign_fs
cargo +nightly-2026-01-16 test
```

The images are remade as [`testimages/README.md`](testimages/README.md)
says.
