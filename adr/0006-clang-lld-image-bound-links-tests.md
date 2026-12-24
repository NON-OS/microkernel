# ADR 0006, links tests: each test and the revert it catches

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; the store of L1, the walk of L2 and the gate of L3 built ([L1](0006-clang-lld-image-bound-links-built-l1.md), [L2](0006-clang-lld-image-bound-links-built-l2.md), [L3](0006-clang-lld-image-bound-links-built-l3.md)), the rest not built. Each test fails on main or under its planted
revert; each revert is planted once and run before its unit lands. Host
tests live in `userland/fs_proofs/src/` beside `vfs_rooted_tests.rs` and
`vfs_link_gate_tests.rs`. `R` is a run `/tmp/rustc/<w>.<n>`, `C` a child
root `R/child/1`, `D` the root `R/child/2`.

## L0, the gate held shut: `vfs_rooted_link_shut_tests.rs`

| Test | Planted revert it catches |
|---|---|
| sender 0 acting for a pid rooted at `R`, `OP_SYMLINK /tmp/x` and `OP_SYMLINK R/l`: EACCES; for a pid whose root is `Unknown`: EACCES; pid 0 for itself (`Kernel`): EACCES; for an unrooted pid at `/tmp/x`: made, as today | the shut test asks `held`, which passes sender 0 (the link at `/tmp/x` is made) |

L3 changes this test on purpose: the `R/l` case becomes a made link.

## L1, the store: `vfs_rooted_link_store_tests.rs`

| Test | Planted revert it catches |
|---|---|
| root `R`: a link at `R/a` made; at `R` EPERM; at a sibling run EPERM; at `/tmp/x` EPERM. Root `/ws/r`: `/ws/r/a` EPERM. Root `/tmp`: `/tmp/cc/<w>.<n>/l` EPERM; root `/`: the same | `rooted_place` reads "the same tool tree" for strictly below `R` (the sibling is made); "at or below" for strictly below (the link at `R` answers EEXIST, not EPERM); the `/tmp/` rule dropped (`/ws/r/a` made); rule 4 dropped (the root `/tmp` case is made) |
| `place_holds_hidden` over an injected tree list holding `/tmp/tc/cargo`: an unrooted and a rooted link at `/tmp/tc` EPERM, on make and on move | the second clause of rule 4 dropped |
| from `R/a/l`: `x`, `../x`, `.`, `..` and absolute `R/x` made; `../..`, `../../x`, `../../<w>.<n>/x` that leaves and comes back, `/`, `/etc`, an absolute sibling run, `R/../R/x`, `/` then `R` (a doubled slash), and with root `/tmp` the targets `/tmp/cc/<w>.<n>/x` and `/tmp/cc/../b`, EPERM | `fold` then a test of the end alone (the leave and come back is made); a reading clamped at `R` (`../../x` made); an absolute text read against `R` (`/etc` made); no rule 4 in the reading (the `/tmp/cc` target made); rule 4 tested at the end alone (`/tmp/cc/../b` made); a prefix compared by components after folding (the doubled slash made) |
| an unrooted maker keeps every case of `link_place` and of the target of today | `make_link` asks `rooted_place` for `Unrooted` |
| 128 links over `R`, `C` and `D` by three pids, the next ENOSPC from any; the pool filled to 512 by test stamps, then a make from a run that holds fewer than 128: ENOSPC, while an unrooted maker still makes one; two nested roots outside the trees 32 each, the 33rd of one ENOSPC; four outside stamps at 32, the first link of a fifth stamp ENOSPC | the run bound counted by stamp (`R`, `C`, `D` pass 128); no `ROOTED_LINKS` (the run with room makes it); one pool for both (the unrooted make fails); no `STAMP_LINKS` (the 33rd is made); no `OUTSIDE_LINKS` (the fifth stamp makes it) |
| `reap_if_due` runs, as the runner runs it, and only then the makers of some links end; a make finds the pool full: the sweep runs and the make succeeds; a second full make within `REAP_GAP_MS` asks no liveness (a counting fake); one ask for each distinct maker | no sweep (the make fails ENOSPC, since the reaper already ran); the sweep on the clock of the reaper (likewise); one ask a link |
| a full pool whose makers all live: ENOSPC, no link dropped | a sweep that drops the oldest links when full |
| a run at its own 128 and a full pool: ENOSPC with no liveness asked | the sweep asked before the run bound |
| 128 stamps outside the trees, the next ENOSPC, while a run still makes a link | no `OUTSIDE_LINKS` (the outside make succeeds) |
| the reaper drops a stamp in a run, a stamp outside the trees and an unstamped link, each of an ended maker | the reaper skips stamped links (the run link stays) |
| a rename by the maker inside `R`: `R/a/l` to `R/b/l` made; `R/a/b/l` naming `../../x` to `R/l` EPERM, nothing moved; of the directory `R/a/b` to `R/b` EPERM; of `R/a` to `R/z/a` made; with root `/tmp/b`, an escaping rename EPERM | `rename_link` keeps `link_place` for a stamped link (the move inside `R` fails); the directory rename skips the reading |
| a rename whose moved link name would pass 255 bytes ENAMETOOLONG, nothing moved, for an unrooted and a rooted caller | `move_names` with no bound |
| a recursive removal and `rmdir_run` of a run drop every link at or below it, of every maker and stamp | `drop_links_under` dropped from `drop_tree` |
| a listing of `/tmp` and `/`, with and without `LIST_CHILDREN`, by an unrooted caller and by one rooted at `/tmp`, names nothing below a tool tree; a listing of `R` by the tool names the link | the unfiltered loop of `query.rs` or of `children.rs`, each planted alone |

## L2, the walk: `vfs_rooted_link_follow_tests.rs`

| Test | Planted revert it catches |
|---|---|
| `follow` of a link stamped `C`, the gate admitting all, its target moved by a direct store write to read above `C`: EACCES | the stamped link read by `fold` |
| the chain: `C/src` naming `../../tool/src` stamp `R`, `C/out` naming `src` stamp `C`; the tool opens `C/out/lib.rs` for write: EACCES, nothing in `R/tool` changes | use by a root that holds the stamp (the pack file is truncated) |
| a rename whose two paths pass 30 links each: ELOOP; a hop whose path passes 255 bytes and a later absolute link that brings it back short: ENAMETOOLONG | a counter for each path (80 hops); the length checked at the end alone (the short path is served) |
| sender 0 acting for a pid at `R`: an open through its own link that lands outside `R` after a direct store write, and a rename whose second path leads through a link out of `R`, EACCES, which `fold_within` alone refuses; and the cases only `within` refuses: an unlink of a link at `/tmp/u/l` EACCES, a rename of `R/l` to `/tmp/y` EACCES (EPERM from `rooted_place` without it), a recursive rmdir of `/tmp/v` whose one link is `/tmp/v/a/l` EACCES | `within` dropped for sender 0 (the unlink and the rmdir are served, the rename EPERM); "meets a link" without removals (the rmdir is served; gone with `met` since [sender 0](0006-clang-lld-image-bound-root-sender-zero.md): every request is held) |
| a link stamped `C`: followed and read by the pid rooted at `C` and by a second pid rooted at `C`; EACCES to follow, read or rename for the tool at `R`, a pid at `D`, an unrooted pid, and sender 0 for no pid; a no-follow stat by the tool answers a link with the length of its text and no text | the bare maker test kept (the second pid fails); "holds the stamp" for "equals" (the tool reads the text); the no-follow stat held to equality (the runner cannot see the link) |
| a link stamped `R` in `C`: EACCES to the pid at `C` for follow, readlink and no-follow stat; `C/here` naming `.` stamp `C`, the tool reads `C/here/src`: EACCES | containment read the wrong way; the rule not asked of a link on the way of a readlink |
| an unstamped link of pid P met by P rooted at `R`: EACCES | the rooted caller let through an unstamped link |
| a rename of a link, of a directory that holds one, onto one, each by a caller whose root is not the stamp, the same pid among them: EACCES | `foreign_links` comparing the pid alone |
| `OP_SYMLINK` and an `OP_MKDIR` through a link, with a fake root source that answers another root at its second ask: the gate, the walk and the handler use the first; `Unknown` EACCES | the link or mkdir handler asks again; `Unknown` folded into `Unrooted` |
| `canonicalize` of `nonos-std`, through `canon_walk`, over a `readlink` that returns link texts, driven over the store as the tool at `R`: `C/m` naming `d/e/f`, `C/d/e/f/l` naming `../../../tool/x`, the tool canonicalizes `C/m/l` and `C/out/lib.rs`: each answers EACCES, never a path in `R/tool`; the same for `realpath` in tests K1 | readlink served to a root that holds the stamp (the pack path is returned) |
| sender 0 for a pid at `R` stats `<tree>/<w>.<m>/a` of another run, once with a link there and once without: EACCES both times, and the walk is not entered | the walk run before the gates as sent (the walk entered) |
| `Kernel` unlinks a link: served; `Unknown` unlinks one: EACCES; root `/`, from `/tmp/a/l`, the absolute `/tmp/x` made | the removal held to `Kernel` like a use; the prefix rule read literally for `/` (refused) |

## K1 to K3, the clients

| Test | Planted revert it catches |
|---|---|
| K1, the C library tests: `symlink` then `readlink` answer the text; `lstat` of a link is `S_IFLNK` with the length of its text; `cc_test_rm_tree` over a link of a child removes the link; over an own link `R/d` naming the directory `e`, it removes the link and `R/e` keeps its contents; a rename of a dangling link is made; a rename of a file onto an own link to a directory replaces the link; an `O_NOFOLLOW` open of a link is ELOOP; `realpath` over a link, and with `OP_READLINK` refused as under L0, `realpath` of an ordinary path below the root resolves | `lstat` sent with flags 0 (`cc_test_rm_tree` empties `R/e`); `unlinkat` stat that follows (EISDIR at `R/d`); `renameat` stat that follows (the dangling rename fails); `O_NOFOLLOW` dropped (the open follows); `readlink` left answering EINVAL; EACCES of a readlink taken as an error with no stat (the ordinary path fails under L0) |
| K2, `test_runner_ends.py` of each tool: a link dropped between the listing and the `lstat`, and between the `lstat` and the `unlink`: the run is removed, exit 0 | ENOENT taken as a failure (exit 2) |
| K3, `canon_walk` tests: the tool at `R` canonicalizes `C/m/../x`, `C/m` a link of the child: EACCES; with `OP_READLINK` refused as under L0, an ordinary path below the root resolves | goes on past a refused readlink with no stat (answers `C/x`); EACCES taken as an error with no stat (the ordinary path fails) |

## L3, the gate open: `vfs_rooted_link_gate_tests.rs`

| Test | Planted revert it catches |
|---|---|
| `within` admits `OP_SYMLINK` and `OP_READLINK` with one path inside the root, refuses one outside, and a payload with no path | `paths_named` 0 (the payload with no path is admitted); `paths_named` 2 (every link op refused) |
| `tool_served` answers ENOENT to an unrooted pid, to a pid rooted in another run, and to sender 0 for no pid, for a readlink of a link in a run | `OP_READLINK` removed from `named` in `paths.rs` (no path asked) |
| `vfs_link_gate_tests.rs` turned to assert `rooted_op` for the two ops; `vfs_rooted_tests.rs` unchanged | a list of `rooted_op` rewritten by more than the two ops |

## L4, booted

| Test | Planted revert it catches |
|---|---|
| a step `run.links` of the rustc-test steps file: the tool makes `R/target/l` naming `x` and reads through it; a build script makes `OUT_DIR/l` and reads it itself, and the tool reading it is EACCES; `../../..` and `/etc` EPERM; a link the tool sets down in the root of a child is EACCES to that child; the runner exits 0, and the next run of the tree prints no `[VFS] run reclaim` line | `rooted_op` without `OP_SYMLINK` (EACCES, the build fails); no `fold_within` (`../../..` made); use by a root that holds the stamp (the tool reads the build script link) |
| the same step of the cc-test steps file, `libx.so` naming `libx.so.1`, which ld.lld reads | as above |

Both steps are written, not yet booted. Each tries the link of another
root while its maker lives, since the file service drops a link soon
after its maker ends. In cc-test
([`links.c:120`](../userland/nonos_llvm/cc/links.c#L120 "cc_test_links"))
the probe `userland/nonos_llvm/test/link_probe.c`, run in the child,
makes `m` and waits for `done`, and the tool reading `m` is EACCES
([`links.c:110`](../userland/nonos_llvm/cc/links.c#L110 "theirs")).
`tools/nonos_llvm/test_links.py` holds that order against a model of the
rules, and fails the step when the model reads `m` as a broken stamp
rule would. In rustc-test
([`links.rs:104`](../userland/nonos_rustc/drive/links.rs#L104 "step"))
the tool lays `out/l` naming `out/x` under its own root, as `R/target/l`
says, and the build script of `userland/nonos_rustc/test/links` makes
`OUT_DIR/l` and waits while the tool tries it
([`links.rs:72`](../userland/nonos_rustc/drive/links.rs#L72 "tried")).
The refusals of both are held on NONOS alone, so each Linux reference
reads every link. The steps files then start `cc-test 13` and
`rustc-test 9`, each step alone, for the reclaim line.
