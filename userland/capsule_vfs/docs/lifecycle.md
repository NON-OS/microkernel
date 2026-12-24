# capsule_vfs: lifecycle, failures and the implemented surface

How `capsule_vfs` starts, serves and fails, and what it implements today; part of [capsule_vfs](../README.md).

## Runtime lifecycle

1. `_start` sets up the 320 MiB heap (`VFS_HEAP`), enough for the store loaded
   whole plus a replaced file new bytes and the request buffers; the kernel
   backs a page only when it is first touched, so this reserves address space,
   not RAM a small store never uses.
2. `run` seeds the tree (`/docs`, `/tmp`, `/capsules`, `/home/nonos/...`, a
   readme and sample files), writes one `[VFS] serving, store status NN` line,
   and serves.
3. on idle polls a resumable load stages the store: header, table, then each
   payload, checking the digest of each entry. a damaged entry is left out and
   counted rather than failing the whole load. staged entries appear under
   their paths, owned by pid 0.

## Failure model

- store status codes: 0 loaded, 1 no NONOS disk, 2 transport, 3 short read,
  6 over budget, 7 refused read, 8 bad request, 9 bad container, 10 refused
  overwrite, 11 no memory, 12 no room, 14 a load that left damaged entries out.
  the desktop shell says the store could not be read for 3, 6 and 9, and that
  a damaged entry was left out and the rest loaded for 14.
- store errors reach callers as `ENOSPC` (no room), `ENODEV` (no disk), `EIO`
  (a disk that failed) or `EUCLEAN` (a store that does not decode).
- file-table errors map to `ENOENT`, `EBADF`, `ENOSPC`, `EACCES`, `EEXIST`,
  `ENOTEMPTY`, `EISDIR` and `EINVAL`; a request longer than the receive buffer
  gets `EMSGSIZE`.

## Current implemented surface

the 26 ops, the FileSystem gate, the in-RAM file table with per-owner shares
([`src/store/fdtable`](../src/store/fdtable)), the resumable store loader and ordered store writer
([`src/blk`](../src/blk)), the handle reaper, the journal, search and the change-generation
counter. a build with the `seed-audio-store` feature also seeds `/audio` with
the test tone; no audio ships in the image otherwise.
