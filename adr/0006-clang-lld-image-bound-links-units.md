# ADR 0006, links units: the order of the work

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; L0, L1, L2,
L3, K1, K2 and K3 built, as [below](#l0-built) and for L1 to L3 on their own pages ([L1](0006-clang-lld-image-bound-links-built-l1.md), [L2](0006-clang-lld-image-bound-links-built-l2.md), [L3](0006-clang-lld-image-bound-links-built-l3.md)), the rest not built; sender 0 is held on every request since [sender 0](0006-clang-lld-image-bound-root-sender-zero.md). No unit lands before the review of this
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
| L3 | the gate: L0 lifted for `Rooted`, `rooted_op` admits `OP_SYMLINK` and `OP_READLINK`, `paths_named` one path each; `vfs_link_gate_tests.rs` and the L0 test changed on purpose; the ABI note of the two ops ([`services.toml:89`](../abi/services.toml#L89 "SYMLINK"), [`services.toml:91`](../abi/services.toml#L91 "READLINK")) and `docs/abi/errors-posix.md` say the rooted rule | TRUST PATH | `vfs_rooted_link_gate_tests.rs` |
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
- **L3** lands only after L0 to L2 and K1 to K3 are on main; all are.
- **L4** runs on a development image first, after L3.

## L0, built

- The one root of a request:
  [`caller_root.rs:44`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L44 "caller_root")
  reads `CallerRoot` for the sender, or for sender 0 the pid it names:
  pid 0 is `Kernel` and the kernel is not asked; a pid the kernel cannot
  answer, whose root does not fit 4096 bytes or is not text, is `Unknown`
  ([`kernel_root.rs:35`](../userland/capsule_vfs/src/server/fs_gate/kernel_root.rs#L35 "kernel_root")).
- The gate:
  [`caller_root.rs:76`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L76 "OP_SYMLINK")
  never passes sender 0 for the two link ops; it served only `Unrooted`
  until L3 held `Rooted` to `within`. `Kernel` and `Unknown` are EACCES
  from the rooted gate, by every sender.
  [`root_ask.rs:32`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L32 "held_by") is the whole of
  `held`, so the host proofs run the gate the vfs runs, over the kernel
  answer of the shim
  ([`file_root.rs:32`](../userland/fs_proofs/libc_shim/src/file_root.rs#L32 "mk_file_root")).
- The tests:
  [`vfs_rooted_link_shut_tests.rs:72`](../userland/fs_proofs/src/vfs_rooted_link_shut_tests.rs#L72 "the_link_ops_are_held_within_a_root")
  sends both ops through the gate, the link pass and the handlers, by
  sender 0 for a pid at `R`, an `Unknown` pid and pid 0, and by the
  rooted and the unknown pid themselves: EACCES, no link made, but for
  the rooted pid inside `R`, which since L3 makes and reads its link.
  [`vfs_rooted_link_shut_tests.rs:94`](../userland/fs_proofs/src/vfs_rooted_link_shut_tests.rs#L94 "the_root_of_a_request_is_asked_once_and_never_for_pid_0")
  holds the four values to the kernel answer, and
  [`vfs_rooted_link_shut_tests.rs:120`](../userland/fs_proofs/src/vfs_rooted_link_shut_tests.rs#L120 "held_is_the_rooted_gate_and_refusal_answers_its_no")
  holds `held` and `refusal` to their text.
- The reverts, each planted once and caught: the gate passing sender 0
  as `held` did (the link at `/tmp/x` is made); `held` passing sender 0
  before the gate; the verdict or-ed with sender 0; `Unknown` read as
  unrooted; `refusal` passing sender 0; `Kernel` served; no second ask of
  a long root.

## K3, built

- The walk:
  [`canon_walk.rs:77`](../toolchain/nonos-std/sys/fs/nonos/ops/canon_walk.rs#L77 "is_link")
  answers a readlink refused to a rooted caller below its root by a stat
  that does not follow: a link, or a refused stat, is the error; anything
  else is no link. `canonicalize` gives it `lstat`
  ([`canonicalize.rs:45`](../toolchain/nonos-std/sys/fs/nonos/ops/canonicalize.rs#L45 "is_symlink")),
  so every component below the root is known to exist and the stat of the
  result goes. The notes of `canon_walk.rs` and `ops/links.rs` that a
  rooted caller makes no link go.
- The tests:
  [`vfs_canonicalize_rooted.rs:89`](../userland/std_pal_proofs/tests/vfs_canonicalize_rooted.rs#L89 "a_link_of_the_child_refused_to_the_tool_is_an_error_not_a_folder")
  has the tool at `R` canonicalize `C/m/../x`, `C/m` a link of the
  child: EACCES.
  [`vfs_canonicalize_rooted.rs:100`](../userland/std_pal_proofs/tests/vfs_canonicalize_rooted.rs#L100 "with_readlink_shut_an_ordinary_path_below_the_root_resolves")
  shuts readlink as L0 does: an ordinary path below the root resolves.
- The reverts, each planted once and caught: the walk going on past a
  refused readlink with no stat (answers `C/x`); EACCES taken as an
  error with no stat (the ordinary path fails).

## K2, built

- The runners: `cc_test_rm_tree` of cc-test, moved out of `runner.c`
  ([`tree.c:56`](../userland/nonos_llvm/cc/tree.c#L56 "errno != ENOENT")),
  and `remove` of rustc-test
  ([`tree.rs:28`](../userland/nonos_rustc/drive/tree.rs#L28 "remove_in"))
  take ENOENT from the listing, `lstat`, `unlink` or `rmdir` of an entry
  below the run as that entry gone. ENOENT of the run itself stays a
  failure, as does every other errno. The C walk lists a folder again
  after each removal, so a name it took as gone and is listed again is an
  error, ENOENT, not a walk that never ends
  ([`tree.c:45`](../userland/nonos_llvm/cc/tree.c#L45 "again")).
- The tests:
  [`test_runner_ends.py:56`](../tools/nonos_llvm/test_runner_ends.py#L56 "test_an_entry_dropped_while_the_run_goes_is_gone")
  of cc-test and
  [`test_runner_ends.py:62`](../tools/nonos_rustc/test_runner_ends.py#L62 "test_an_entry_dropped_while_the_run_goes_is_gone")
  of rustc-test drop `out/link` just before its `lstat` and just before
  its `unlink`, and the folder `work` just before its listing and its
  `rmdir`, through a preloaded library
  ([`drop_build.py`](../tools/nonos_llvm/drop_build.py)): the run is
  removed, exit 0. In both files, a name listed and never found, an
  `unlink` or `rmdir` refused EPERM, and the run gone before its own
  `rmdir` each exit 2 with the reason.
- The reverts, each planted once and caught. In C: ENOENT taken as a
  failure (each drop exits 2); ENOENT of the run taken as gone (exit 0);
  every errno below the run taken as gone (EPERM is not the reason); no
  check on a name listed again (the run never ends). In Rust: ENOENT
  taken as a failure at the listing, the stat, the `unlink` and the
  `rmdir`, one revert each (that drop exits 2); every `rmdir` errno below
  the run taken as gone (EPERM is not the reason); ENOENT of the run at
  its `rmdir` taken as gone, and the run passed as an entry below itself
  (exit 0).
- Nothing of K2 waits on L1 or L2. No link of a child is dropped under the
  runner until L3 lets a rooted child make one; K2 lands first, as the
  order asks.

## K1, built

- Built: `symlink` and `readlink` send the link ops, `lstat` and
  `fstatat` with `AT_SYMLINK_NOFOLLOW` show a link of the caller as
  `S_IFLNK`, and `realpath` as below.
- The calls that meet a link itself:
  [`userland/nonos_musl/overlay/src/nonos/fd.c:1819`](../userland/nonos_musl/overlay/src/nonos/fd.c#L1819 "do_unlinkat") stats the name of `unlinkat`
  without following, so a link to a directory is unlinked, never EISDIR;
  [`userland/nonos_musl/overlay/src/nonos/fd.c:1749`](../userland/nonos_musl/overlay/src/nonos/fd.c#L1749 "do_rename") stats both names of `renameat`
  the same way, so a dangling link moves and a file replaces an own link
  to a directory. `open` with `O_NOFOLLOW` is ELOOP at an own link
  ([`fd.c:829`](../userland/nonos_musl/overlay/src/nonos/fd.c#L829 "O_NOFOLLOW")) and sends `REQ_NOFOLLOW`, so a
  link the library has not seen made is the ELOOP of the walk.
  `utimensat` with `AT_SYMLINK_NOFOLLOW` sends `REQ_NOFOLLOW`
  ([`fd.c:489`](../userland/nonos_musl/overlay/src/nonos/fd.c#L489 "do_utimens")), which sets the times of an own link
  itself, as Linux does (its [own page](0006-clang-lld-image-bound-links-built-times.md)); the file it names
  keeps its own.
- The walk:
  [`realpath.c:31`](../userland/nonos_musl/overlay/src/misc/realpath.c#L31 "not_a_link")
  answers a readlink refused to a rooted caller below its root by a stat
  that does not follow: a link, or a refused stat, is the error; anything
  else is no link, as `canon_walk.rs` has it
  ([`realpath.c:96`](../userland/nonos_musl/overlay/src/misc/realpath.c#L96 "not_a_link(output)")).
  Every component below the root is then known to exist, so the stat of
  the result goes. `readlink`, which answers a refused `OP_READLINK` by a
  lookup, makes it one that does not follow, so a link of the caller
  keeps the refusal and is never read as the folder it names
  ([`links.c:80`](../userland/nonos_musl/overlay/src/nonos/links.c#L80 "S_ISLNK")).
  The notes of `root_prefix.c` and `links.c` that a rooted caller makes
  no link go.
- The tests:
  [`realpath_link_tests.c:30`](../userland/nonos_musl/test/fake/realpath_link_tests.c#L30 "realpath_link_shut")
  refuses every readlink as L0 does: an ordinary path below the root
  resolves, an own link and a link of another process are EACCES.
  [`realpath_tests.c:99`](../userland/nonos_musl/test/fake/realpath_tests.c#L99 "realpath_link")
  holds a missing name below the root to ENOENT, and
  [`link_refusal_tests.c:66`](../userland/nonos_musl/test/fake/link_refusal_tests.c#L66 "link_rooted")
  a rooted `readlink` of its own link to EACCES.
  [`link_unlink_tests.c:34`](../userland/nonos_musl/test/fake/link_unlink_tests.c#L34 "link_unlink_dir") unlinks an own
  link to a directory, whose contents stay;
  [`link_move_tests.c:29`](../userland/nonos_musl/test/fake/link_move_tests.c#L29 "link_rename_dangling") renames a
  dangling link,
  [`link_move_tests.c:41`](../userland/nonos_musl/test/fake/link_move_tests.c#L41 "link_rename_onto") a file onto an own
  link to a directory,
  [`link_move_tests.c:56`](../userland/nonos_musl/test/fake/link_move_tests.c#L56 "link_open_nofollow") opens a link to
  a directory and one to a file with `O_NOFOLLOW`: ELOOP;
  [`link_move_tests.c:71`](../userland/nonos_musl/test/fake/link_move_tests.c#L71 "link_open_unnoted") does so at a link
  the library never noted, and
  [`link_move_tests.c:80`](../userland/nonos_musl/test/fake/link_move_tests.c#L80 "link_utimens") sets the times of an own link
  with `utimensat` and `AT_SYMLINK_NOFOLLOW`, which `lstat` shows, the
  file it names unchanged, and the link of another process EACCES.
- The reverts, each planted once and caught: EACCES taken as an error
  with no stat (the ordinary path fails); EACCES taken as no link with
  no stat, and a link the stat shows taken as no link (each walks into
  the own link and answers ENOENT, not EACCES); a refused stat taken as
  no link (the missing name resolves); `readlink` answering a refusal by a
  stat that follows (its own link reads EINVAL); the `unlinkat` stat that
  follows (EISDIR at the link); either `renameat` stat that follows (the
  dangling rename is ENOENT, the rename onto the link EISDIR); the
  `O_NOFOLLOW` check dropped (the link to a directory opens it), or the
  flag not sent (the unnoted link opens its file); `AT_SYMLINK_NOFOLLOW`
  of `utimensat` dropped (the file the link names takes the times); the
  times of a link read from its birth word, or the one for the other
  (`lstat` shows other times than were set).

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
