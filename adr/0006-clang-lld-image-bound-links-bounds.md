# ADR 0006, links bounds: budgets, run end and teardown

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; the store of L1, the walk of L2 and the gate of L3 built ([L1](0006-clang-lld-image-bound-links-built-l1.md), [L2](0006-clang-lld-image-bound-links-built-l2.md), [L3](0006-clang-lld-image-bound-links-built-l3.md)), the rest not built. The errno of every refusal is on the
[errors](0006-clang-lld-image-bound-links-errors.md) page.

## Budgets

| Bound | Value | Counted over | Refusal |
|---|---|---|---|
| a run | 128, `RUN_LINKS`, new | stamped links whose stamp lies in the same run `<tree>/<w>.<n>`, whoever made them | ENOSPC |
| a root outside the tool trees | 32, `STAMP_LINKS`, new | stamped links with the same stamp | ENOSPC |
| stamps outside the tool trees | 128, `OUTSIDE_LINKS`, new | stamped links whose stamp lies in no tool tree | ENOSPC |
| every rooted maker | 512, `ROOTED_LINKS`, new | stamped links | ENOSPC |
| an unrooted process | 128, `OWNER_LINKS` as today ([`links.rs:39`](../userland/capsule_vfs/src/store/fdtable/links.rs#L39 "OWNER_LINKS")) | unstamped links of the maker | ENOSPC |
| every unrooted maker | 1024, `MAX_LINKS` as today ([`links.rs:38`](../userland/capsule_vfs/src/store/fdtable/links.rs#L38 "MAX_LINKS")) | unstamped links | ENOSPC |
| a target, a link name | 255 bytes ([`links.rs:41`](../userland/capsule_vfs/src/store/fdtable/links.rs#L41 "MAX_TARGET")), a moved name too | each | EINVAL, ENAMETOOLONG |
| hops | 40 a request, both paths of a rename together | each request | ELOOP |

A run counts its tool and its 4 children together, so no child takes more
than the run has. The two pools keep rooted runs from taking the links of
the desktop, and the reverse. The store holds at most 1536 links, each name
and target at most 255 bytes. ENOSPC is the answer today for a full store
([`util.rs:45`](../userland/capsule_vfs/src/server/handlers/util.rs#L45 "ENOSPC")).

**The order.** A make asks the bounds of the run or stamp and of the
outside stamps first, and refuses ENOSPC with no sweep: a caller at its
own bound frees nothing by sweeping. Only a full rooted pool sweeps.

A root outside the tool trees is counted by its stamp: two nested roots
`R/1` and `R/2` of two local builds are two stamps of 32 each, and
`OUTSIDE_LINKS` bounds every such stamp together at 128, whatever number
of children an unrooted parent roots. The other 384 of the pool are the one live run of each of
the three tool trees, 128 each, which always fit. **Accepted denial:**
four stamps at their 32 fill `OUTSIDE_LINKS`, and one local build with
four nested roots holds them all and refuses every other local build; the
ADR 0024 table adds
trees, so more than three live runs may meet a full pool; the pool is
weighed again when that table lands.

## When a link goes

- **Its maker ends.** The reaper drops every link of an ended maker,
  stamped or not, within `REAP_GAP_MS` as today
  ([`reap.rs:38`](../userland/capsule_vfs/src/server/reap.rs#L38 "drop_links_of_ended"),
  [`sweep.rs:28`](../userland/capsule_vfs/src/store/fdtable/rooted/sweep.rs#L28 "REAP_GAP_MS")).
  **Cost:** a link made by a short-lived process goes with it, even for a
  process that shares its root; a tool makes its links in its own process.
  Until the reap, a pid given to another process gains nothing: a stamped
  link asks the root, never the pid.
- **Its directory goes**, below.
- **A full rooted pool.** The make drops the links of every ended maker
  once more, as the reaper drops them, and counts again, asking
  `mk_pid_alive` once for each distinct maker
  ([`sweep.rs:34`](../userland/capsule_vfs/src/store/fdtable/rooted/sweep.rs#L34 "sweep_links")). Every link in
  the pool then has a live maker, so no link of a live run is dropped; the
  sweep only closes the lag of the reaper, and when every maker lives the
  make is ENOSPC. It keeps a clock of its own, apart from the reaper that
  runs before every dispatch
  ([`runner.rs:50`](../userland/capsule_vfs/src/server/runner.rs#L50 "reap_if_due")),
  and runs at most once each `REAP_GAP_MS`; within that gap a full pool is
  ENOSPC with no sweep. With the three trees of today the bounds alone
  sum to 512, so the sweep serves the trees the ADR 0024 table adds.

## Run end and teardown

- **The runner.** It removes `<run>` at every end it reaches, by `lstat`
  and `unlink`, following no link
  ([`tree.c:26`](../userland/nonos_llvm/cc/tree.c#L26 "cc_test_rm_tree"),
  [`tree.rs:17`](../userland/nonos_rustc/drive/tree.rs#L17 "remove")).
  The root of the tool holds every stamp of its run, so its stat that does
  not follow sees a link of a child as a link, with no text, and it
  removes it. Two client units make that true: the C library sends
  `REQ_NOFOLLOW` for `lstat` and reports `S_IFLNK`, which it does not
  today (K1), and both runners take ENOENT of an entry below the run as
  gone, since the reaper may drop a link of an ended child between the
  listing and the `lstat` (K2) ([units](0006-clang-lld-image-bound-links-units.md)).
- **The directory goes.** A recursive removal and the reclaim of an ended
  run at the start of the next of its tree drop every link at or below the
  directory, of every maker and stamp
  ([`rmdir.rs:43`](../userland/capsule_vfs/src/store/fdtable/rmdir.rs#L43 "rmdir_run"),
  [`rmdir.rs:57`](../userland/capsule_vfs/src/store/fdtable/rmdir.rs#L57 "drop_links_under")).
  A run whose makers all ended holds no link after the reap.
- **The root is torn down** when its directory is removed, by the runner,
  the reclaim, or the boot, since the store lives in memory and links are
  never persisted
  ([`links.rs:23`](../userland/capsule_vfs/src/store/fdtable/links.rs#L23 "persisted")).
  No root comes back: `<n>` counts up within a boot and `<boot>` is drawn
  at each boot, so no later run holds a root an old stamp names.
