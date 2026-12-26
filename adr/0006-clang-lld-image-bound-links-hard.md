# ADR 0006, links: hard links refused by rule, in the order of Linux

Part of the [links](0006-clang-lld-image-bound-links.md) pages of ADR 0006:
a record of `link` and `linkat` in the C library, built with its tests
and planted reverts, after a review that accepted its design in its fourth
round. Not a trust path: the vfs, its gates and the ABI are unchanged.

## The gap

The store keeps one name per file: an entry holds its name and its bytes
together ([`types.rs:41`](../userland/capsule_vfs/src/store/fdtable/types.rs#L41 "File")),
and the vfs has no link op. The C library answered `link` and `linkat`
with EPERM before it read an argument. A missing source, a name that is
taken, a name under `/toolchains` and a bad flag all read EPERM, where
Linux gives ENOENT, EEXIST, EROFS and EINVAL. CPython mailbox takes EPERM
to mean no hard links and renames instead, and FileExistsError to mean the
name is taken. So a dot-lock already held was renamed over.

cargo and rustc reach `link` through Rust std, which answers Unsupported
with no request
([`links.rs:59`](../toolchain/nonos-std/sys/fs/nonos/ops/links.rs#L59 "link")),
and fall back to a copy. A Linux tar runs in the Linux personality, whose
`linkat` is a copy. Neither changes here; only C programs and CPython see
this record.

## The rule

No call makes a second name or a copy. Each is answered as Linux answers
on a file system with no hard links: every check Linux makes before it
asks the file system, in its order, through stats any process may send,
and EPERM at the end
([`hard_link.c:116`](../userland/nonos_musl/overlay/src/nonos/hard_link.c#L116 "__nonos_linkat")).
fd.c routes both calls there in place
([`userland/nonos_musl/overlay/src/nonos/fd.c:2011`](../userland/nonos_musl/overlay/src/nonos/fd.c#L2011 "SYS_link")).

| Step | Answer |
|---|---|
| a flag but `AT_SYMLINK_FOLLOW` or `AT_EMPTY_PATH` | EINVAL |
| the source NULL | EFAULT |
| an empty source: with `AT_EMPTY_PATH` the open file, as Linux 6.10 allows a caller for a file it opened, else | EBADF or the stat errno; ENOENT |
| the source, not followed unless `AT_SYMLINK_FOLLOW` or a last `/`, `/.`, `/..` | its stat errno; ENOTDIR for a non-folder asked as one |
| the new name: resolved, then a last `/.` or `/..` | its errno; a folder is EEXIST, else ENOTDIR |
| the new name taken | EEXIST |
| its folder missing; a free name with a last `/` | ENOENT |
| its folder on `/toolchains` | EROFS |
| the source on another mount than that folder | EXDEV |
| the new name in `/capsules`, `/etc/nonos-recon` or `/pkg` | EACCES |
| anything else, a folder included | EPERM |

The trailing slash and the dots are read from the raw name, as normalise
drops both. A folder that is a file was already ENOTDIR by the stat of the
name; the stat of the folder is needed for a missing one, which the stat
of the name alone reads as a free name
([`hard_link.c:85`](../userland/nonos_musl/overlay/src/nonos/hard_link.c#L85 "parent_of")).

## Where a name lives

A mount is read from what a stat answers, not from the name, so a link
followed on the way is placed where it leads
([`hard_link_place.c:41`](../userland/nonos_musl/overlay/src/nonos/hard_link_place.c#L41 "__nonos_link_mount")):

- a character device, one of the library, never reaches the vfs;
- the vfs gives a /pkg entry bit 63 of its inode number and a /toolchains
  entry bit 62 with bit 63 clear
  ([`ino.rs:54`](../userland/capsule_vfs/src/store/fdtable/ino.rs#L54 "PKG_BIT")).
  The hash part of a /pkg number may hold bit 62, so bit 63 is read first;
- a stat with no number (a folder known only from a listing) carries the
  hash of its path from fd.c, and is placed by its path, by whole
  components.

The source is placed by its own stat, a handle by its fstat (a pipe, a
socket or any kind but a file or folder is outside the vfs), and the new
name by the stat of its folder. EROFS is the answer the vfs gate gives a
write to `/toolchains`; EACCES is the answer the vfs gives a create in its
read-only trees
([`is_read_only.rs:21`](../userland/capsule_vfs/src/server/handlers/path/is_read_only.rs#L21 "READ_ONLY_ROOTS"))
([`hard_link_place.c:60`](../userland/nonos_musl/overlay/src/nonos/hard_link_place.c#L60 "__nonos_link_place")).

Rooted callers, link counts and unlink need no rule of their own. A
rooted caller is answered EACCES for a name outside its root, by the
stat the root gate refuses. `st_nlink` stays 1 for a file and 2 for a
folder, which is true, as no file has a second name; unlink of a name
removes the file, as before.

## Tests and reverts

hard_link_tests.c and hard_link_fd_tests.c, under
`userland/nonos_musl/test/fake/`, run on the fake vfs. Each case gives an
exact errno, and each test ends holding that no second name stands and the
source still stats as a file with `st_nlink` 1: names and their order,
mounts, followed links, folders with no number, handles, and a rooted
caller. The fake answers a STAT of a /pkg or /toolchains entry with the
number ino.rs computes (fake_ino.c). `/pkg/lib` hashes with bit 62 set,
and the store paths `/tmp/w/g` and `/tmp/w/real/f` hash with bit 63 and
bit 62, so a copy of either hash that drifts fails a case; hard_numbers
pins the three numbers.

reverts_hard_link.py holds 43 planted reverts, each caught by its named
test: each check taken out, each order turned, each tree left out of the
list, each mount rule read the other way. `link-hard-eperm` now takes the
new `case SYS_link` line out.

## Limits

- No booted run. A taken name is now EEXIST, so mailbox raises
  ExternalClashError for a held dot-lock where it renamed over it: the
  fix, which test_mailbox has yet to show booted. Two processes that both
  see no lock both rename; only a real link closes that.
- A name taken by the link of another process stats EACCES to this one,
  so `link` answers EACCES there, where `symlink` answers EEXIST.
- The read-only trees, the two number bits and the hash of fd.c are
  written twice. A new tree or mount in the vfs answers EPERM until a line
  is added here: still a refusal.
- `/pkg` to `/pkg` is EACCES, the vfs answer, where Linux gives EROFS. A
  folder with no number reached through an own link is placed by the link
  path. An own link to `/dev/null`, followed, is ENOENT, as stat answers.
- std keeps Unsupported and the Linux personality keeps its copy.
