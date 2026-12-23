# ADR 0006, links units: the order of the work

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; not built. No unit lands before the review of this
amendment accepts it, and each lands with its tests and its planted
reverts run, in the order of the table. L0 shuts the two link ops to
every rooted caller, sender 0 acting for one included, before anything
else changes; L3 opens them last, once the checks of L1 and L2 and the
client units K1 to K3 are on main.

| Unit | What it does | Class | Tests |
|---|---|---|---|
| L0 | `CallerRoot` for the two link ops: `Unknown`, `Kernel` and `Rooted` refused EACCES for every sender, sender 0 included | TRUST PATH | `vfs_rooted_link_shut_tests.rs` |
| L1 | the store: `Link` gains `stamp`, the links kept in a map by name; `make_link` and `read_link` take `CallerRoot`; `rooted_place`, `fold_within`, no place that holds a hidden tree; the run bound, `STAMP_LINKS`, `OUTSIDE_LINKS`, the two pools, the bounds asked before the sweep, the sweep with its own clock; the moves checked again and every moved link name held to 255 bytes; `shown_links` in `query.rs` and `children.rs` | TRUST PATH | `vfs_rooted_link_store_tests.rs` |
| L2 | the walk: `link` gives the stamp; use under the same root in `follow`, in `foreign_links` and for the last link of a readlink; the no-follow stat served to a root that holds the stamp, with no text; `fold_within` for a stamped link; one hop counter a request and the length at each hop; `CallerRoot` for every request that meets a link as the place page defines it, `within` asked of every path as sent and as landed for sender 0 too, the one answer carried to the walk, the link handlers and the mkdir handler | TRUST PATH | `vfs_rooted_link_follow_tests.rs` |
| K1 | the C library: `symlink`, `symlinkat` send `OP_SYMLINK`; `readlink`, `readlinkat` send `OP_READLINK`; `lstat`, `fstatat` and `statx` with `AT_SYMLINK_NOFOLLOW` send `REQ_NOFOLLOW` and report a link as `S_IFLNK`; `unlinkat` and `renameat` stat their names without following, so a link to a directory is unlinked and a dangling link renamed; `open` with `O_NOFOLLOW` and `utimensat` with `AT_SYMLINK_NOFOLLOW` send `REQ_NOFOLLOW`; `realpath` reads link texts, and on EACCES from a readlink below the root asks a no-follow stat: a link or a refused stat is an error, anything else is not a link; the note of `root_prefix.c` that a rooted caller makes no link goes | not trust path | tests K1 |
| K2 | the runners: ENOENT from the listing, `lstat`, `unlink` or `rmdir` of an entry below the run taken as gone, in C and in Rust | not trust path | `test_runner_ends.py` of each tool, a link dropped between the listing and the `lstat` |
| K3 | `canon_walk.rs` of `nonos-std`: on PermissionDenied from a readlink below the root, a no-follow stat: a link or a refused stat is an error, anything else is not a link, as K1 has `realpath`; its note and that of `ops/links.rs` that a rooted caller makes no link go | not trust path | tests K3 |
| L3 | the gate: L0 lifted for `Rooted`, `rooted_op` admits `OP_SYMLINK` and `OP_READLINK`, `paths_named` one path each; `vfs_link_gate_tests.rs` and the L0 test changed on purpose; the ABI note of the two ops ([`services.toml:82`](../abi/services.toml#L82 "SYMLINK"), [`services.toml:84`](../abi/services.toml#L84 "READLINK")) and `docs/abi/errors-posix.md` say the rooted rule | TRUST PATH | `vfs_rooted_link_gate_tests.rs` |
| L4 | the booted steps `run.links` of cc-test and rustc-test | not trust path | the steps themselves |

## What each unit must hold

- **L0** lands first and alone. Until L3, no rooted caller makes or reads
  a link by any sender, so L1 and L2 widen nothing; they only tighten, as
  the [errors](0006-clang-lld-image-bound-links-errors.md) page lists.
  `Unknown` stays refused after L3.
- **L1** keeps `link_place` byte for byte for `Unrooted`. `make_link` takes
  the root with no default, so no path into the store makes a rooted link
  as unrooted.
- **L2** asks the kernel for the root at most once a request.
- **K1 to K3** change no answer of vfs and land before L3, so no runner,
  library or canonical walk meets a rooted link before it handles one.
  Under L0 a rooted readlink is EACCES; the no-follow stat of K1 and K3
  then finds no link, so `realpath` and `canonicalize` of an ordinary path
  below the root resolve at every step of the order.
- **L3** lands only after L0 to L2 and K1 to K3 are on main.
- **L4** runs on a development image first, after L3.

## What is not changed

The tool trees and their list, the run root and its name, the tool gate,
the owned and read-only gates, the rule of every op but the two, and the
kernel. No new kernel call is asked: the root comes from MkFileRoot as
today. The Rust standard library already sends `OP_SYMLINK`,
`OP_READLINK` and `REQ_NOFOLLOW`; the C library does not, hence K1.

**Out of scope: the go port.** It answers `Symlink` ENOSYS and `Readlink`
EINVAL, and its `Lstat` follows, so the go tool makes no link after this
amendment, as before it; a later record ports the three calls. That
describes the port alone: the gate admits the two ops by root, so a
program in a `/tmp/go` run that sends `OP_SYMLINK` itself is held to the
same place, stamp, budget and teardown rules as any rooted maker.
