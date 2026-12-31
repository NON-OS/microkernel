# capsule_vfs: the wire format, state, operating rules, release and verification

The wire format of `capsule_vfs`, the state it owns, its operating rules, and what a release must show; part of [capsule_vfs](../README.md).

## Wire format

magic `0x4E4F_5646` ("NOVF"), version 1, a 20-byte little-endian header: magic
`u32`, version `u16`, op `u16`, flags `u16`, two pad bytes, `request_id` `u32`,
`payload_len` `u32` (which is `4 + body`). a reply reuses the header, then a
4-byte `i32` status, then the body ([`src/protocol/encode.rs`](../src/protocol/encode.rs)). a reply record
name carries a `u8` length prefix, so a name normalized to 256 bytes
(`MAX_WIRE_NAME` is 255) is skipped rather than truncated into a desync.

a list reply is a run of such records, a `/` after a directory. With
`LIST_LINKS` in its flags byte, alone or with `LIST_CHILDREN`, each link the
caller made ends in a NUL that the length counts
([`userland/capsule_vfs/src/store/fdtable/shown.rs:57`](../src/store/fdtable/shown.rs#L57 "mark"));
to any other caller a link stays a plain name, as only its maker follows it,
and a name holding NUL is left out, so the NUL is only ever the mark. The
flag is asked for, and an unknown bit is `EINVAL`
([`userland/capsule_vfs/src/server/handlers/list.rs:108`](../src/server/handlers/list.rs#L108 "asked")),
so a reader that knows no mark never meets one.

## State ownership

the file table and the open-handle table are the capsule alone, in its heap;
no other process touches them. every file is owned by the pid that created it,
except the seed, the kernel files and the packages staged from disk, which
are owned by pid 0. the on-disk store is the capsule to write; the sealed
data volume is the kernel (`src/fs/blockfs_volume`), those of not this capsule.

## Operating rules

- hold one owner to `PER_OWNER_FDS` (512, half of `MAX_OPEN_FDS` 1024) open
  handles, so no client can refuse every other open on the machine.
- hold one owner to a quarter of the names the store holds (`owner_share`),
  never fewer than `NAMES_PER_OWNER` (2048, a quarter of `MAX_FILES` 8192);
  a larger budget holds a name for each 32 KiB of it, at most `NAMES_CEIL`
  (32768, `names_for`), and a name is found by a search of their sorted order, not by a walk
  of every entry ([`src/store/fdtable/lookup.rs`](../src/store/fdtable/lookup.rs));
  one file to `MAX_FILE_BYTES` (256 MiB), and every file together to
  a quarter of memory, at least `DATA_BYTES_MAX` (160 MiB) and at most 4 GiB
  ([`src/store/fdtable/budget_size.rs`](../src/store/fdtable/budget_size.rs)), reserved fallibly so a large write is refused
  with `ENOSPC` instead of aborting the store ([`src/store/fdtable/budget.rs`](../src/store/fdtable/budget.rs)).
  The heap is bound with that cap and maps only its floor: pages are backed
  as files use them, never ahead.
  pid 0 is held to none of these.
- close the handles of a client that ended without closing them: looked for
  every two seconds while requests arrive, and at once when an open finds no
  room ([`src/server/reap.rs`](../src/server/reap.rs), [`src/store/fdtable/reap.rs`](../src/store/fdtable/reap.rs)), using `MkPidAlive`.
  the handles of the kernel (owner 0) are never taken.
- remove the `/linux-private/` files of a Linux run that ended without
  removing them, on the same sweep.
- store writes are ordered so a power cut leaves the old table or the new one:
  an append places every payload (`MAX_WRITE_BYTES` 8192 at a time) before
  writing anything and commits the header sector last; a removal copies the
  last descriptor over the dropped one and lowers the count last
  ([`src/blk/store_write.rs`](../src/blk/store_write.rs), [`src/blk/store_room.rs`](../src/blk/store_room.rs), [`src/blk/store_drop.rs`](../src/blk/store_drop.rs)).

## Release target

0.9.2.

## Release evidence

`userland/fs_proofs` runs the real store, block layer, protocol and handlers on
the host, including the per-owner shares, the budget, the FileSystem gate,
reaping, and appends and removals cut short. `userland/nonos_disk_map` holds
the store on-disk layout and its tests. build and sign with
`make nonos-mk-vfs`, `nonos-mk-vfs-sign`, `nonos-mk-vfs-verify`.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x04000018`, `Debug` optional only.
- [ ] the FileSystem gate refuses a sender without FileSystem that is not pid 0.
- [ ] `/linux-home` and `/linux-private` are refused to a caller without
      ForeignExec, and left out of listings, searches and the journal.
- [ ] `userland/fs_proofs` passes, including budget, reaping and torn writes.
- [ ] store append and removal leave the old or the new table on a power cut,
      never a half-written one.

## Verification

[`src/protocol/types.rs`](../src/protocol/types.rs) fixes the ops, magic and limits; [`src/protocol/encode.rs`](../src/protocol/encode.rs)
fixes the reply layout; [`src/store/fdtable/budget.rs`](../src/store/fdtable/budget.rs) fixes the shares and the
160 MiB floor of the budget; `userland/nonos_disk_map/src/container.rs` fixes the on-disk
container (`NONOSTR1`, LBA 256, 512 entries, 96 and 20 MiB). every number,
op, endpoint and cap in [the parts of this README](../README.md#parts) is set in those files, and `userland/fs_proofs`
exercises the store, the gate and the torn-write ordering end to end on the
host.
