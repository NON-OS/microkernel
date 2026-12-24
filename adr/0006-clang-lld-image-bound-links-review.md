# ADR 0006, links review: the rounds, the findings, the conditions

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Each round is a hostile security review held apart from the
author, told to reject if any path lets a rooted process reach, name or
alias anything outside its root. It read the pages and the code they cite;
it ran nothing.

## Round 1: REJECT

| Finding | Class | Response | Where met |
|---|---|---|---|
| 1. A listing of `/tmp` walks the links with no filter, so a link in a run would show its path, the boot word and a name a child chose | blocking | `shown_links` with the rule of `shown`; a listing test with each unfiltered loop planted | [place](0006-clang-lld-image-bound-links-place.md#listings), L1, [tests](0006-clang-lld-image-bound-links-tests.md) |
| 2. "One root a request" gave no root for sender 0, and a root the kernel cannot answer was read as unrooted | blocking | `CallerRoot`, three values, for the caller of the request; `Unknown` EACCES; sender 0 for a rooted pid held to `within`; the sentence on the two checks corrected | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), [use](0006-clang-lld-image-bound-links-use.md#how-a-link-is-followed) |
| 3. The gate is not shut until L3: sender 0 skips `rooted_op` | blocking | L0 shuts both ops to every rooted or unknown caller, sender 0 included, before any other unit | [units](0006-clang-lld-image-bound-links-units.md), L0 test |
| 4. A root that holds the tool trees, `/tmp` or `/`, could place or name a link in another run | condition | rule 4: no place and no reading step in a hidden tree that does not hold the root | [place](0006-clang-lld-image-bound-links-place.md#where-a-link-may-stand) |
| 5. A rename lengthens a link name past 255 bytes with no bound | condition | every moved name held to 255 bytes, ENAMETOOLONG, for every caller | [use](0006-clang-lld-image-bound-links-use.md#moves), [errors](0006-clang-lld-image-bound-links-errors.md) |
| 6. The sweep on a full budget shares the clock of the reaper and so never runs | condition | a clock of its own, one liveness ask for each distinct maker; the test runs `reap_if_due` first | [bounds](0006-clang-lld-image-bound-links-bounds.md#when-a-link-goes) |
| 7. The shared pool lets runs starve each other; nested roots each get a budget | condition | stated as an accepted denial, weighed again with the ADR 0024 table; nested roots counted by stamp, stated | [bounds](0006-clang-lld-image-bound-links-bounds.md#budgets) |
| 8. The stamp check is missing from `foreign_links` and the stat branch | condition | the rule of use in both, in L2, with tests by the same pid under another root | [use](0006-clang-lld-image-bound-links-use.md), L2 |
| 9. Several planted reverts are not caught | condition | `named` in place of `scope`; a rename inside a run that must succeed; the `paths_named` reason corrected; three pids at three roots; the booted case set inside the root of the child; `vfs_link_gate_tests.rs` changed in L3 | [tests](0006-clang-lld-image-bound-links-tests.md) |
| 10. The errno table is incomplete | condition | rows for copy, rmdir, rename onto a directory, UTF-8, a path that does not normalize, `Unknown`, sender 0, length | [errors](0006-clang-lld-image-bound-links-errors.md) |
| 11. The drop and second admit changes unrooted callers and needs a mutable store | condition | withdrawn: a stamped link is used by root, not by pid, so the tool uses the links of its children and no retry is asked; unstamped links keep the rule of today | [use](0006-clang-lld-image-bound-links-use.md#the-stamp-and-who-may-use-a-link) |
| 12. A reused pid with another root leaves a stuck link | note | a stamped link asks no pid; an unstamped one goes with its maker as today | [use](0006-clang-lld-image-bound-links-use.md) |
| 13. Links of a build script or an `ln` child cannot be read by the tool and go when the maker ends | note | met: use by root lets the tool read them, and a stamp in a run lives until the run directory goes | [use](0006-clang-lld-image-bound-links-use.md), [bounds](0006-clang-lld-image-bound-links-bounds.md#when-a-link-goes) |
| 14. A follow rescans every link at each component | note | the links kept in a map by name, worst case stated | [use](0006-clang-lld-image-bound-links-use.md#how-a-link-is-followed) |
| 15. The ENOENT rule of the runner needs detail | note | withdrawn with finding 11: the root of the tool holds every stamp of its run, so the runner looks at every link and is not changed | [bounds](0006-clang-lld-image-bound-links-bounds.md#run-end-and-teardown) |

Later rounds overtook three responses: those to findings 11 and 13 rest
on use by a root that holds the stamp, which round 3 replaced by use under
the same root, and the runner of finding 15 is changed after all, by K2,
since links now go with their maker (round 4, condition 2).

## Round 2: REJECT

| Finding | Class | Response | Where met |
|---|---|---|---|
| 1. A child aliases `<run>/tool/` through a chain of links of two stamps, each hop read against its own stamp | blocking | a bound for each path of a walk, narrowed to each stamp passed and never widened; the paragraph on the maker rule rewritten with the chain; a chain test with "each hop held to its own stamp alone" planted | [use](0006-clang-lld-image-bound-links-use.md#the-stamp-and-who-may-use-a-link), L2 |
| 2. The pool sweep lets one root drop the links of a live run whose link makers ended | blocking | a run is live while the owner of its directory entry is alive and rooted at it, or a maker in it is alive and rooted inside; no link of a live run is swept, ENOSPC instead; the acceptance sentence deleted; a test | [bounds](0006-clang-lld-image-bound-links-bounds.md#when-a-link-goes), L1 |
| 3. Which requests `CallerRoot` covers is stated three ways | condition | the two link ops and every request whose walk meets any link; `within` of every path as sent and as landed, for sender 0 too; decision 3 says the same | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), [index](0006-clang-lld-image-bound-links.md#decision) |
| 4. Rule 4 does not refuse a place above a hidden tree | condition | the second clause of rule 4, stamped and unstamped, make and move; a test over an injected list | [place](0006-clang-lld-image-bound-links-place.md#where-a-link-may-stand) |
| 5. The hop bound and the cost claim do not match the code | condition | one counter a request, the length at each hop, the cost restated; both tests | [use](0006-clang-lld-image-bound-links-use.md#how-a-link-is-followed) |
| 6. The budget text is wrong on the number of runs and silent on the order | condition | the bounds asked before the sweep; `OUTSIDE_LINKS` of 128, so three live runs always fit; the ADR 0024 trees named as the accepted denial | [bounds](0006-clang-lld-image-bound-links-bounds.md#budgets) |
| 7. Five tests do not catch their revert or prove nothing | condition | `reap_if_due` before the first make; the runner exit and no reclaim line; sender 0 through a link; "at or below" planted for rule 2; `/tmp/cc/../b` | [tests](0006-clang-lld-image-bound-links-tests.md) |
| 8. The rename length rule has two scopes | condition | link names alone, on every page; file names keep the rule of today | [use](0006-clang-lld-image-bound-links-use.md#moves), [errors](0006-clang-lld-image-bound-links-errors.md) |
| 9. Errno rows are missing | condition | `Unknown` and `Kernel` at a walk, the bound, a place that holds a hidden tree, an absolute text not spelled as the root | [errors](0006-clang-lld-image-bound-links-errors.md) |
| 10. "Once a request" contradicts the second ask of mkdir | note | the mkdir handler takes the same answer | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), L2 |
| 11. `run_start` finds ended runs from files alone | note | no orphan found; kept as is, since the run entry cannot go while links stand below it | none needed |

Round 3 replaced the bound of finding 1 by use under the same root, and
the run liveness of finding 2 by links that go with their maker.

## Round 3: REJECT

| Finding | Class | Response | Where met |
|---|---|---|---|
| 1. A child aliases `<run>/tool/` through the text of its own link, which the runtime of the tool folds by text | blocking | use under exactly the same root: the tool never reads the text of a link of its child; a caller whose root holds the stamp sees only that it is a link; the bound of a walk dropped as no longer needed | [use](0006-clang-lld-image-bound-links-use.md#the-stamp-and-who-may-use-a-link) |
| 2. The chain still works through `realpath` and `canonicalize`, one readlink a component | blocking | closed by the same rule: the link of the child is EACCES to the tool at the first readlink; a test drives the real `canon_walk` and `realpath` | [use](0006-clang-lld-image-bound-links-use.md), [tests](0006-clang-lld-image-bound-links-tests.md) |
| 3. The rule is not asked of the last link of a readlink | condition | asked in the walk for every link on the way and in the store for the last link, both under the same root; test | [use](0006-clang-lld-image-bound-links-use.md#how-a-link-is-followed), [errors](0006-clang-lld-image-bound-links-errors.md), L2 |
| 4. The outside budget contradicts itself, and one root starves the rest | condition | `STAMP_LINKS` 32 under `OUTSIDE_LINKS` 128; the test corrected; four local builds at their bound named as the accepted denial | [bounds](0006-clang-lld-image-bound-links-bounds.md#budgets) |
| 5. "Meets a link" is undefined for removal and moved trees | condition | defined: on the way, at the last component, or at or below the source of a rename; removal served to `Kernel`, refused to `Unknown`; rows | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), [errors](0006-clang-lld-image-bound-links-errors.md) |
| 6. The errno rows for a full budget are incomplete | condition | one row for each bound with no sweep, one for the pool after or within the gap of a sweep | [errors](0006-clang-lld-image-bound-links-errors.md) |
| 7. An absolute target is always refused for root `/` | note | stated: for `/` every absolute text starts at `/`; test | [place](0006-clang-lld-image-bound-links-place.md#how-a-target-is-read) |
| 8. The pool sweep is unreachable with three trees | note | stated; with every stamped link gone at maker end the sweep only closes the lag of the reaper, and the run liveness of round 2 is no longer needed | [bounds](0006-clang-lld-image-bound-links-bounds.md#when-a-link-goes) |
| 9. Sender 0 is not held to the root when no link is met | note | recorded as open, outside this amendment; closed by [sender 0](0006-clang-lld-image-bound-root-sender-zero.md) | [sender 0](0006-clang-lld-image-bound-root-sender-zero.md) |
| 10. `mkdir_all` makes directories above the root | note | recorded as open, outside this amendment | [index](0006-clang-lld-image-bound-links.md#open-outside-this-amendment) |
| 11. `canon_walk.rs` goes stale at L3 | note | named in L3 | [units](0006-clang-lld-image-bound-links-units.md) |

## Round 4: ACCEPT WITH CONDITIONS

No op sequence was found that lets a rooted process reach, name or alias
anything outside its root. The child link chain, a link set at a future
child root, moves of a tool link by a child or of stamped links by an
unrooted process, a reused pid, and a directory swapped after a canonical
walk each fail as designed. The conditions, each met as below:

| Condition | Where met |
|---|---|
| 1. The claim that the C library sends both ops removed; a unit before L3 makes it send them and `REQ_NOFOLLOW`, report `S_IFLNK`, with `rm_tree` tests over a link of a child and an own link to a directory; go named; "no runner changes" corrected | [units](0006-clang-lld-image-bound-links-units.md), K1 and the go paragraph; [bounds](0006-clang-lld-image-bound-links-bounds.md#run-end-and-teardown); [tests](0006-clang-lld-image-bound-links-tests.md), K1 |
| 2. Both runners take ENOENT of an entry below the run as gone, before L3, with a test that drops a link between listing and `lstat` | units K2; bounds, run end; tests K2 |
| 3. `canon_walk` returns PermissionDenied below the root as an error; a `C/m/../x` test with its revert; the row says it drives `canonicalize`; `realpath` runs over a readlink that returns texts | units K3; tests K3 and the L2 row on `canonicalize` and `realpath` |
| 4. The sender 0 row gains the unlink and the rename that only `within` refuses, `within` dropped as the revert, and says `fold_within` alone refuses the others | [tests](0006-clang-lld-image-bound-links-tests.md), L2 |
| 5. "Meets a link" covers the path of a removal, both paths of a rename and of a copy; the index and L2 say the same; a recursive rmdir test by sender 0 | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), [index](0006-clang-lld-image-bound-links.md#decision), units L2, tests L2 |
| 6. One row and one errno for a rename onto a link, sender 0 naming another run (the rooted gate first), sender 0 outside its root with no link, and `Kernel` at a no-follow stat | [errors](0006-clang-lld-image-bound-links-errors.md), [use](0006-clang-lld-image-bound-links-use.md#the-stamp-and-who-may-use-a-link) |
| 7. The pool test makes from a run with room; the outside test from a fifth stamp; the sweep test ends the makers after `reap_if_due` | tests L1 |
| 8. The four-builds claim replaced: one build with four nested roots may hold all 128 outside links, named as the accepted denial | [bounds](0006-clang-lld-image-bound-links-bounds.md#budgets) |

The notes are taken in: the cost of a link that goes with a short-lived
maker (bounds), a path a child hands the tool (use), the tightenings for
`Kernel` (errors), the notes of `root_prefix.c` and `ops/links.rs` (K1,
K3), and the overtaken responses above. Condition 1 for go is met by
naming it out of scope: a go run makes no link, as before.

## Round 5, confirmation: ACCEPT WITH CONDITIONS

Each of the eight conditions of round 4 was found met. No path was found
that lets a rooted process reach, name or alias anything outside its
root. Four conditions remain, each met as below.

| Condition | Where met |
|---|---|
| 1. `realpath` and `canonicalize` of an ordinary rooted path work at every step of the order, readlink still refused under L0: on EACCES from a readlink below the root, a no-follow stat decides; a test with readlink refused | [units](0006-clang-lld-image-bound-links-units.md), K1, K3 and their rule; [tests](0006-clang-lld-image-bound-links-tests.md), K1, K3 |
| 2. Sender 0 for a rooted pid gets one errno for a path in a tool tree outside its root, link or none, and the store is not asked first | [place](0006-clang-lld-image-bound-links-place.md#the-root-of-a-request), [errors](0006-clang-lld-image-bound-links-errors.md), tests L2 |
| 3. K1 names `unlinkat`, `renameat`, `open` with `O_NOFOLLOW` and `utimensat` with `AT_SYMLINK_NOFOLLOW`, with tests for a dangling rename, a rename onto an own link to a directory and an `O_NOFOLLOW` open | units K1, tests K1 |
| 4. The go tool no longer said to make links; "a go run makes no link" describes the port, and a raw request in a `/tmp/go` run is held to every rule | [use](0006-clang-lld-image-bound-links-use.md), units, out of scope |

The `realpath` case of the L2 row moved to the tests of K1, which it
needs (note 5).
