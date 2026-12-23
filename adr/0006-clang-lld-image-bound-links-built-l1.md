# ADR 0006, links built: the store, L1

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006: the record of unit L1 of the
[units](0006-clang-lld-image-bound-links-units.md) page, built
with its tests and planted reverts, after a review that accepted it.

- The store: [`links.rs:47`](../userland/capsule_vfs/src/store/fdtable/links.rs#L47 "stamp") stamps a link with the
  root of its maker, a normalized path alone
  ([`stamp.rs:29`](../userland/capsule_vfs/src/store/fdtable/rooted/stamp.rs#L29 "pub struct Stamp")), in a map by name
  ([`links.rs:40`](../userland/capsule_vfs/src/store/fdtable/links.rs#L40 "type Links")). [`make.rs:38`](../userland/capsule_vfs/src/store/fdtable/rooted/make.rs#L38 "make_link")
  takes `CallerRoot` with no default and refuses a name past 255 bytes;
  [`make.rs:94`](../userland/capsule_vfs/src/store/fdtable/rooted/make.rs#L94 "read_link") reads a stamp to its root alone.
- Place and reading: [`place.rs:54`](../userland/capsule_vfs/src/store/fdtable/rooted/place.rs#L54 "rooted_place"),
  the second clause for every link ([`place.rs:71`](../userland/capsule_vfs/src/store/fdtable/rooted/place.rs#L71 "may_stand")),
  and [`fold.rs:48`](../userland/capsule_vfs/src/store/fdtable/rooted/fold.rs#L48 "fold_within"), refused, never clamped.
  A root that is a tool tree itself lies in no run, so it is refused EPERM.
- The budgets: [`budget.rs:59`](../userland/capsule_vfs/src/store/fdtable/rooted/budget.rs#L59 "link_room") asks the run,
  stamp and outside bounds before the pool, and only a full rooted pool
  sweeps, on its own clock ([`sweep.rs:34`](../userland/capsule_vfs/src/store/fdtable/rooted/sweep.rs#L34 "sweep_links")).
- Moves and listings: [`rename.rs:41`](../userland/capsule_vfs/src/store/fdtable/rename.rs#L41 "links_may_move") asks
  [`moves.rs:40`](../userland/capsule_vfs/src/store/fdtable/rooted/moves.rs#L40 "links_may_move") before anything moves;
  [`shown.rs:48`](../userland/capsule_vfs/src/store/fdtable/shown.rs#L48 "shown_links") filters both listings.
- Held behind L0: the link handlers took a second answer after the gate
  and hand the store only `Unrooted`
  ([`dispatch.rs:119`](../userland/capsule_vfs/src/server/dispatch.rs#L119 "shut_to_rooted"),
  [`caller_root.rs:106`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L106 "shut_to_rooted")); L2 carries one answer
  instead. mkdir takes the same `CallerRoot` and refuses `Unknown`
  ([`mkdir.rs:88`](../userland/capsule_vfs/src/server/handlers/mkdir.rs#L88 "CallerRoot::Unknown")).
- The tests: each L1 row of the tests page, split by subject:
  [`vfs_rooted_link_store_tests.rs:45`](../userland/fs_proofs/src/vfs_rooted_link_store_tests.rs#L45 "a_rooted_link_stands"),
  [`vfs_rooted_link_budget_tests.rs:52`](../userland/fs_proofs/src/vfs_rooted_link_budget_tests.rs#L52 "a_run_counts"),
  [`vfs_rooted_link_sweep_tests.rs:31`](../userland/fs_proofs/src/vfs_rooted_link_sweep_tests.rs#L31 "a_full_pool_sweeps"),
  [`vfs_rooted_link_move_tests.rs:26`](../userland/fs_proofs/src/vfs_rooted_link_move_tests.rs#L26 "a_move_is_read_again"),
  [`vfs_rooted_link_list_tests.rs:38`](../userland/fs_proofs/src/vfs_rooted_link_list_tests.rs#L38 "a_listing_names_nothing"), with
  [`vfs_rooted_link_handler_tests.rs:43`](../userland/fs_proofs/src/vfs_rooted_link_handler_tests.rs#L43 "a_root_that_turns_rooted") for the hold
  and [`vfs_run_handler_tests.rs:37`](../userland/fs_proofs/src/vfs_run_handler_tests.rs#L37 "a_root_the_kernel_cannot_answer") for mkdir.
- The reverts: each of the L1 rows, planted once and caught; and the
  hold let through, the link ops falling through to readlink, a read by a
  root that holds the stamp, nested stamps counted by containment either
  way, `Unknown` read as unrooted by mkdir.
- Open for L2: `link_at` gives no stamp and listing marks are by pid.
