# ADR 0006, links built: the times of a link

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006: a change of the store after K1 of the
[units](0006-clang-lld-image-bound-links-units.md) page, on the trust
path, built with its tests and planted reverts after a review that
accepted its design: `utimensat` with `AT_SYMLINK_NOFOLLOW` sets the
times of a link itself, as Linux does.

- The store: a link keeps its access and modification times, both its
  birth until set, and moves them with it on a rename; no read moves
  them. [`link_times.rs:31`](../userland/capsule_vfs/src/store/fdtable/link_times.rs#L31 "set_link_times") sets them
  for any caller the rule of use admits (its unrooted maker, or any
  process held exactly to its stamp), under the one answer of the
  request, checked here again whatever the walk asked; any other caller,
  a root that only holds the stamp included, is EACCES. Links stand only
  below /tmp, in no read-only part, so the read-only check of SETTIMES
  never meets one.
- The walk: [`link_rules.rs:45`](../userland/capsule_vfs/src/server/link_rules.rs#L45 "OP_STAT | OP_SETTIMES") lets SETTIMES asked
  not to follow on to its handler, and
  [`link_rules.rs:70`](../userland/capsule_vfs/src/server/link_rules.rs#L70 "OP_READLINK | OP_SETTIMES") refuses it EACCES at a link
  the caller may not use; with follow the landed path is no link.
- The handler: [`settimes.rs:62`](../userland/capsule_vfs/src/server/handlers/settimes.rs#L62 "set_link_times") sets the link
  when asked not to follow, with the one root dispatch holds for the
  request; the NOFOLLOW stat writes the modified, accessed and birth
  times ([`stat.rs:100`](../userland/capsule_vfs/src/server/handlers/stat.rs#L100 "link_body")), and the C library
  reads each from its own word
  ([`link_stat.c:47`](../userland/nonos_musl/overlay/src/nonos/link_stat.c#L47 "mtime")), st_ctime the modified time.
- The tests:
  [`vfs_link_times_tests.rs:113`](../userland/fs_proofs/src/vfs_link_times_tests.rs#L113 "the_maker_sets_the_times_of_its_link_and_the_named_file_keeps_its_own")
  sets both times, then each with the other omitted;
  [`vfs_link_times_refusal_tests.rs:30`](../userland/fs_proofs/src/vfs_link_times_refusal_tests.rs#L30 "another_pid_or_root_is_refused_and_sender_0_acts_for_the_pid_it_names")
  refuses another pid, sender 0 for it, the kernel for itself, a pid the
  kernel cannot answer, a root that holds the stamp and another root, and
  sets as sender 0 for the maker and as a pid held to the stamp;
  [`vfs_link_times_refusal_tests.rs:51`](../userland/fs_proofs/src/vfs_link_times_refusal_tests.rs#L51 "the_walk_refuses_before_the_handler") and
  [`vfs_link_times_refusal_tests.rs:61`](../userland/fs_proofs/src/vfs_link_times_refusal_tests.rs#L61 "the_store_checks_the_answer_again_past_the_walk")
  hold each check alone;
  [`vfs_link_times_kept_tests.rs:31`](../userland/fs_proofs/src/vfs_link_times_kept_tests.rs#L31 "the_nofollow_stat_shows_them_and_no_read_moves_them"),
  [`vfs_link_times_kept_tests.rs:51`](../userland/fs_proofs/src/vfs_link_times_kept_tests.rs#L51 "without_nofollow_the_named_file_is_set_and_a_moved_link_keeps_its_times")
  and [`vfs_link_times_kept_tests.rs:63`](../userland/fs_proofs/src/vfs_link_times_kept_tests.rs#L63 "dispatch_hands_settimes_the_one_answer_of_the_request")
  hold the start times of a new link (each its birth), the stat, the
  reads, a follow, a rename and the one answer, asked once a request.
- The reverts, each planted once and caught: a new link starting with
  its access, or its modification, time at 0; the walk refusing SETTIMES
  ELOOP again; `may_look` for `may_use` in the store, and in the walk; the
  check of the walk dropped, and that of the store; the stat writing the
  birth three times, or the accessed and modified words swapped; the
  store setting the one time for the other, or an omitted time as 0; a
  rename taking the times back to the birth; a readlink, or a NOFOLLOW
  stat, moving the accessed time; dispatch asking the kernel again for
  the handler; the handler naming the sender for the caller; the kernel
  for itself served; the handler setting the named file when asked not
  to follow.
