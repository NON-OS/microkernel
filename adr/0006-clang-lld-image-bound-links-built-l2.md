# ADR 0006, links built: the walk, L2

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006: the record of unit L2 of the
[units](0006-clang-lld-image-bound-links-units.md) page, built
with its tests and planted reverts, after a review that accepted it.

- One answer a request: dispatch holds the ask in a
  [`caller_root.rs:41`](../userland/capsule_vfs/src/store/fdtable/caller_root.rs#L41 "pub struct OneRoot")
  ([`dispatch.rs:33`](../userland/capsule_vfs/src/server/dispatch.rs#L33 "OneRoot::new")), asked at the first need
  and never again, a spent ask read as `Unknown`. The gates, the walk, the
  list and mkdir handlers
  ([`dispatch.rs:65`](../userland/capsule_vfs/src/server/dispatch.rs#L65 "OP_MKDIR")) and the link handlers
  ([`dispatch.rs:120`](../userland/capsule_vfs/src/server/dispatch.rs#L120 "one.get().clone()")) read it; the tool gate too
  ([`root_ask.rs:40`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L40 "tool_held")). A root past 256 bytes
  still costs the kernel two calls inside that one ask, the second answer
  the only one read.
- The rule of use: [`stamp.rs:65`](../userland/capsule_vfs/src/store/fdtable/rooted/stamp.rs#L65 "may_use") and
  [`stamp.rs:78`](../userland/capsule_vfs/src/store/fdtable/rooted/stamp.rs#L78 "may_look"), asked by the walk, the
  store and the listing marks
  ([`shown.rs:57`](../userland/capsule_vfs/src/store/fdtable/shown.rs#L57 "fn mark")); `link_at` gives the stamp
  ([`links.rs:77`](../userland/capsule_vfs/src/store/fdtable/links.rs#L77 "link_at")).
- The walk: [`link_follow.rs:67`](../userland/capsule_vfs/src/server/link_follow.rs#L67 "may_use") asks the rule at
  each link after its gate, reads a stamped link by
  [`fold.rs:31`](../userland/capsule_vfs/src/store/fdtable/rooted/fold.rs#L31 "lead") and holds the length at each hop
  ([`link_follow.rs:83`](../userland/capsule_vfs/src/server/link_follow.rs#L83 "ENAMETOOLONG")), one count a request
  ([`link_walk.rs:56`](../userland/capsule_vfs/src/server/link_walk.rs#L56 "MAX_HOPS")).
  [`link_rules.rs:64`](../userland/capsule_vfs/src/server/link_rules.rs#L64 "refused_use") rules a rename, the last
  link of a readlink and a no-follow stat.
- Meeting a link: the walk marked a link at the last component or at or
  below a removal, a rename or a copy, and admit asked the gates again
  with `met`; both went once sender 0 was held on every request (root
  page, rule 1). admit asks the gates as sent first
  ([`admit.rs:43`](../userland/capsule_vfs/src/server/admit.rs#L43 "refused(req)")), then at each hop and as
  landed: a link on the way changes the path, so the landed check holds it.
  [`caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "within") holds sender 0 to
  `within` of a rooted pid and refuses an `Unknown` one; pid 0 for
  itself removes a link and uses none.
- Held behind L0 still: the link ops stay shut to every rooted caller,
  and the link handlers hand the store only `Unrooted`; L3 opens them.
- The tests:
  [`vfs_rooted_link_follow_tests.rs:59`](../userland/fs_proofs/src/vfs_rooted_link_follow_tests.rs#L59 "moved_out_of_its_stamp"),
  [`vfs_rooted_link_use_tests.rs:50`](../userland/fs_proofs/src/vfs_rooted_link_use_tests.rs#L50 "by_no_other"),
  [`vfs_rooted_link_meet_tests.rs:103`](../userland/fs_proofs/src/vfs_rooted_link_meet_tests.rs#L103 "once_it_meets_a_link"),
  [`vfs_rooted_link_kernel_tests.rs:42`](../userland/fs_proofs/src/vfs_rooted_link_kernel_tests.rs#L42 "removes_none"),
  [`vfs_rooted_link_one_root_tests.rs:80`](../userland/fs_proofs/src/vfs_rooted_link_one_root_tests.rs#L80 "the_first_answer"),
  the listing in
  [`vfs_rooted_link_list_tests.rs:78`](../userland/fs_proofs/src/vfs_rooted_link_list_tests.rs#L78 "by_the_rule_of_use"),
  and `canonicalize` over the store as the tool in
  [`vfs_canon_store.rs:113`](../userland/std_pal_proofs/tests/vfs_canon_store.rs#L113 "no_path_of_its_pack").
- The reverts: each of the L2 rows, planted once and caught; and marks
  by pid, a handler or the tool gate asking again, `Unknown` read as
  unrooted, sender 0 past the link-op gate, the rule skipped on the way
  of a readlink, `foreign_links` by pid, an unknown root removing.
