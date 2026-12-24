# ADR 0006, links built: the gate, L3

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006: the record of unit L3 of the
[units](0006-clang-lld-image-bound-links-units.md) page, built
with its tests and planted reverts, after a review that accepted its
design and one that accepted its code.

- The gate:
  [`caller_root.rs:76`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L76 "link_op") never passes
  sender 0 for the two link ops, so the kernel acting for a rooted pid is
  held to `within` of that root as the pid is;
  [`caller_root.rs:80`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L80 "!link_op") refuses them
  to pid 0 for itself, and an `Unknown` root is refused for every op.
- The ops a rooted caller may make:
  [`rooted_ops.rs:50`](../userland/capsule_vfs/src/server/fs_gate/rooted_ops.rs#L50 "OP_SYMLINK") and
  [`rooted_ops.rs:51`](../userland/capsule_vfs/src/server/fs_gate/rooted_ops.rs#L51 "OP_READLINK") admit the two,
  and nothing else changes;
  [`rooted_ops.rs:58`](../userland/capsule_vfs/src/server/fs_gate/rooted_ops.rs#L58 "paths_named") names one path
  for each, the link path; the target is text the gate never reads.
- The handlers: [`dispatch.rs:120`](../userland/capsule_vfs/src/server/dispatch.rs#L120 "one.get().clone()")
  hands them the one answer of the request in place of the L0 hold, and
  the store refuses `Kernel` and `Unknown` again
  ([`make.rs:61`](../userland/capsule_vfs/src/store/fdtable/rooted/make.rs#L61 "CallerRoot::Unknown")); a read asks
  the rule of use
  ([`make.rs:104`](../userland/capsule_vfs/src/store/fdtable/rooted/make.rs#L104 "may_use")).
- The ABI notes of the two ops
  ([`services.toml:89`](../abi/services.toml#L89 "SYMLINK"),
  [`services.toml:91`](../abi/services.toml#L91 "READLINK")) and the
  [errors](../docs/abi/errors-posix.md#the-link-ops-of-the-file-service)
  page of the ABI say the rooted rule, and so do the notes of
  `root_prefix.c` and `links.c` of the C library, which K1 left saying
  a rooted caller is refused every readlink.
- Not landed before K1: the rest of K1, a `renameat` that stats without
  following and `REQ_NOFOLLOW` for `O_NOFOLLOW` and `utimensat`, lands
  first, as the order of the units page says.
- Known and unchanged from L2: at the name of a link a caller may not
  look at, a make, mkdir or exclusive create answers EEXIST while a
  no-follow stat answers EACCES, so the caller learns that a link stands
  there and nothing of it.
- The tests:
  [`vfs_rooted_link_gate_tests.rs:32`](../userland/fs_proofs/src/vfs_rooted_link_gate_tests.rs#L32 "within_and_the_tool_gate"),
  [`vfs_rooted_link_open_tests.rs:87`](../userland/fs_proofs/src/vfs_rooted_link_open_tests.rs#L87 "inside_its_root_alone"),
  [`vfs_link_gate_tests.rs:52`](../userland/fs_proofs/src/vfs_link_gate_tests.rs#L52 "the_two_link_ops_alone"); changed on
  purpose:
  [`vfs_rooted_link_shut_tests.rs:72`](../userland/fs_proofs/src/vfs_rooted_link_shut_tests.rs#L72 "held_within_a_root"),
  [`vfs_rooted_link_handler_tests.rs:44`](../userland/fs_proofs/src/vfs_rooted_link_handler_tests.rs#L44 "the_handlers_hand_the_store"),
  [`vfs_rooted_link_kernel_tests.rs:53`](../userland/fs_proofs/src/vfs_rooted_link_kernel_tests.rs#L53 "inside_its_root_alone");
  [`vfs_tool_tree_tests.rs:106`](../userland/fs_proofs/src/vfs_tool_tree_tests.rs#L106 "reaches_that_run_alone")
  now covers the two ops unedited.
- The reverts, each planted once and caught: each L3 row of the tests
  page; the gate shut as in L0, `Rooted` passed for both ops or for
  readlink alone, sender 0 passed for a link op, `Kernel` or `Unknown`
  served; the store handed `Unrooted`, `Unknown` read as unrooted by a
  handler, the sender taken as the owner; `rooted_op` without either op;
  dispatch still holding the handlers shut, or asking the kernel again.
