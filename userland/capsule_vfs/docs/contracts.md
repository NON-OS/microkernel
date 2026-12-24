# capsule_vfs: contracts, authority and privacy

What `capsule_vfs` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_vfs](../README.md).

## Microkernel contract

- `MkIpcRecvFrom` (`mk_ipc_recv_from`) receives requests on
  `service:4104:vfs_pool` and hands back the sender pid. replies go to an
  ordinary caller with `MkIpcReply` (`mk_ipc_reply`), and to the kernel
  client (sender pid 0) with `MkIpcSend` (`mk_ipc_send`) to the reply endpoint
  `0x1_0000_0005`, declared as `reply:4105:endpoint.4294967301`.
- `MkCapCheck` (`mk_cap_check`) asks the kernel, on every request, whether the
  sender holds FileSystem.
- `MkStoreRead` and `MkStoreWrite` (`mk_store_read`, `mk_store_write`) read and
  extend the capsule store.
- `MkServiceLookup` (`mk_service_lookup`) finds the `installer` and `policy`
  services for the install and persistence gates.
- `MkPidAlive` (`mk_pid_alive`) finds handles and private files of clients
  that ended. `MkDebug` writes one status line after seeding; `MkExit` ends
  the process if the heap cannot be set up.
- the kernel mirror is `src/fs/vfs_capsule`, which embeds the signed ELF when
  built with `nonos-capsule-vfs` and spawns it with `spawn_vfs_capsule`.

## Interface contract

ops 1 to 32, in [`src/protocol/types.rs`](../src/protocol/types.rs): open, close, read, write, stat,
list, healthcheck, mkdir, unlink, rename, rmdir, copy, truncate, usage,
chmod, seek, the five store ops (`OP_STORE_PERSIST`, `OP_STORE_REMOVE`,
`OP_STORE_STATUS`, `OP_STORE_INSTALL`, `OP_STORE_UNINSTALL`), dirstat,
journal touch and list, search, generation, settimes (the file access
and modification times; stat replies with modified, accessed and birth times),
lock (the advisory locks of flock(2), held by an open handle), and pread and
pwrite (a read or write at a named offset that leaves the handle position
where it was), and symlink and readlink.

a symbolic link stands only below `/tmp` and outside the tool trees, where no
owned, guarded or read-only tree lies, or for a caller held to a file root
strictly below that root and below `/tmp`, above no hidden tree, stamped with it;
only the process that made an unstamped link, or a caller held to the stamp
of a stamped one, reads or moves it; an unrooted maker holds at most 128, a
run 128 stamped links and a stamp outside the trees 32; it is never
persisted and goes when its maker ends
([`src/store/fdtable/links.rs`](../src/store/fdtable/links.rs)). A path
through a link is followed for those callers alone, through at most 40, and each
link passed and the path reached are held to the gate as any named path is
([`src/server/link_walk.rs`](../src/server/link_walk.rs),
[`src/server/link_follow.rs`](../src/server/link_follow.rs)); another
process's link answers `EACCES`, a request that asks not to follow one
`ELOOP` (a stat shows the link, and a settimes sets the times of the link
itself for a caller that may use it, `EACCES` to any other), and mkdir or
an exclusive create at one `EEXIST`. A mkdir with parents through a link
whose target is missing makes that target, as the gate lets it.

every request carries the pid of the caller first; it is kept only when it matches
the sender the kernel stamped, or when the sender is pid 0, the client of the kernel. ordinary writes refuse the `/capsules` tree.

a file or directory is made only in a directory that is there: open with
`O_CREATE` and mkdir answer `ENOENT` for a missing parent and `ENOTDIR` for a
parent that is a file. A name with no entry of its own counts as a directory
when something is stored beneath it, as a listing shows it. mkdir makes the
missing parents only when its flags byte carries `MKDIR_PARENTS`. stat
answers an inode number, fixed for the life of the file, and the permission bits;
chmod keeps them, and an open with `O_WRITE` or a truncate of a file without
its owner-write bit is refused with `EACCES`. list names a directory: its
prefix is normalized as any other path, `EINVAL` when it climbs through
`..`, and answers every name below that directory by whole component, so
`/docs` lists no name of `/docs2`, nor a run named `.1` one of `.10`.

## Authority

the manifest grants `IPC` (`0x08`), `Memory` (`0x10`) and `StoreWrite`
(`0x4000000`): `CAPSULE_REQUIRED_CAPS = 0x04000018`. `Debug` is the optional
`0x100`, folded in only by a `capsule-serial-debug` build through the mirror
`serial_debug_cap()`; with it, one line after seeding says how the store came
up. it has no Keyring (the data volume opens with the machine key), and no
driver, MMIO, IRQ, DMA, PIO, network, admin or direct block-device authority.

it answers the client of the kernel (sender pid 0) and any sender the kernel
says holds FileSystem, and refuses every other request with `EACCES` before
any handler runs ([`src/server/fs_gate.rs`](../src/server/fs_gate.rs)). the kernel is asked with
`MkCapCheck` on each request; no verdict is kept.

a Linux app home (`/linux-home`) and each run private files
(`/linux-private`) are reached only by a caller the kernel says holds
ForeignExec, which only capsule_linux holds; any path a request names is
normalized and asked about first, and a copy or removal of the root is held
off them too. no listing outside those trees, no search and no recent-files
journal shows a name inside them ([`src/server/fs_gate/guard.rs`](../src/server/fs_gate/guard.rs)).

the tool trees, `/tmp/cc` and `/tmp/rustc`, have no owner: a path in one is
served only to a caller the kernel roots inside that tree, and only inside
that root, and the client of the kernel only for a path inside the root of
the pid it names; every other caller is told the path does not exist
([`src/server/fs_gate/tool_tree.rs`](../src/server/fs_gate/tool_tree.rs)). vfs makes both at seed, and no walk
that starts outside one shows it.

`/toolchains` is served read only: an open that would create, truncate,
append or write, and every other op that writes, under it is refused with
`EROFS` before the store is asked, and so is a copy onto, removal or move of
the root that holds it ([`src/server/fs_gate/read_only.rs`](../src/server/fs_gate/read_only.rs)).
It is also a read-only root of the handlers, so a handle opened there never
writes; their `EACCES` never reaches a client, as the gate answers first. A
record a disk holds under it, persisted before this rule, is never loaded
([`src/store/toolchains.rs`](../src/store/toolchains.rs)); it keeps its
place on the disk, as no request can name it to remove it.

## Privacy and persistence

files are held in the 320 MiB heap of the capsule and are gone at power off. a file
reaches the disk only through `OP_STORE_PERSIST`, which the capsule allows only
when the policy service says `Field::Persistent` is true, and only for a file
the caller created. on a boot that keeps nothing an all-zero payload is taken
only as a withdrawal: it replaces, at its own length, a record the disk
already holds, and a name the disk does not hold stays off it
([`src/server/handlers/persist_rule.rs`](../src/server/handlers/persist_rule.rs), [`src/blk/store_withdraw.rs`](../src/blk/store_withdraw.rs)). Any
replacement writes the new bytes to a free extent, repoints the table entry
in one sector, then zeroes the extent the record left
([`src/blk/store_replace.rs`](../src/blk/store_replace.rs)), so the old bytes leave the disk as well as the
table. `OP_STORE_REMOVE` is refused and `OP_STORE_UNINSTALL`
drops only the RAM half on such a boot, so the disk is left as it was found. app installs reach it through `OP_STORE_INSTALL`, from the registered
`installer` only. unlinked files are wiped before their memory is freed
([`src/store/fdtable/zeroize.rs`](../src/store/fdtable/zeroize.rs)).
