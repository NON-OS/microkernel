# ADR 0004: the proofs and tests a staged spawn changes

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed.
A step number names a step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.


- `userland/kernel_proofs/src/artifact_bounds/tests.rs`:
  [`args_match_argv`](../userland/kernel_proofs/src/artifact_bounds/tests.rs#L86 "args_match_argv")
  pins `ELF_MAX`;
  [`pieces_cover_the_blob_once_in_order`](../userland/kernel_proofs/src/artifact_bounds/tests.rs#L94 "pieces_cover_the_blob_once_in_order")
  counts 64 pieces, 1 024 at the new bound;
  [`the_audits_call_no_longer_copies_eighty_mebibytes`](../userland/kernel_proofs/src/artifact_bounds/tests.rs#L25 "the_audits_call_no_longer_copies_eighty_mebibytes")
  sums the image into the heap.
- `hold_tests.rs`: [`biggest`](../userland/kernel_proofs/src/artifact_bounds/hold_tests.rs#L31 "biggest"),
  [`the_audits_five_threads_leave_the_floor`](../userland/kernel_proofs/src/artifact_bounds/hold_tests.rs#L57 "the_audits_five_threads_leave_the_floor"),
  [`every_pattern_of_six_calls_on_every_heap_keeps_both_bounds`](../userland/kernel_proofs/src/artifact_bounds/hold_tests.rs#L67 "every_pattern_of_six_calls_on_every_heap_keeps_both_bounds")
  and [`a_length_past_its_bound_counts_at_its_bound`](../userland/kernel_proofs/src/artifact_bounds/hold_tests.rs#L82 "a_length_past_its_bound_counts_at_its_bound")
  count the image in the heap; they move to the records, and the same
  patterns are run again over frames.
- `glue_tests.rs`: [`the_copy_refuses_first_and_yields_between_pieces`](../userland/kernel_proofs/src/artifact_bounds/glue_tests.rs#L28 "the_copy_refuses_first_and_yields_between_pieces"),
  [`every_caller_names_its_artifact`](../userland/kernel_proofs/src/artifact_bounds/glue_tests.rs#L39 "every_caller_names_its_artifact")
  and [`every_caller_holds_its_bytes_before_it_copies_and_copies_the_image_last`](../userland/kernel_proofs/src/artifact_bounds/glue_tests.rs#L54 "every_caller_holds_its_bytes_before_it_copies_and_copies_the_image_last")
  read `read_blob(Artifact::Elf` in each handler, which becomes the stage.
- `formal/scoreboard.json` lists the functions of `bounds.rs` and `hold.rs`.
- Mirrors of the 16 MiB bound:
  [`copy_flood.rs:30`](../userland/capsule_attack/src/copy_flood.rs#L30 "ELF"),
  [`artifacts.rs:26`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L26 "MAX_ARTIFACT"),
  [`fixtures.rs:22`](../userland/installer_proofs/tests/support/fixtures.rs#L22 "MAX_ARTIFACT")
  and [`spawn.py:35`](../tools/nonos_go_probe/spawn.py#L35 "ELF_MAX").
  `copy_flood.rs` stays at 16 MiB as the open bound and gains a case past it.

No errno table changes, so
[`an_image_the_loader_refuses_is_enoexec_and_a_refused_tag_stays_eacces`](../userland/kernel_proofs/src/process/local_build/refusal_tests.rs#L33 "an_image_the_loader_refuses_is_enoexec_and_a_refused_tag_stays_eacces")
and [`a_line_covers_every_load_error_its_errno_stands_for`](../userland/std_pal_proofs/src/refusal_arms_tests.rs#L50 "a_line_covers_every_load_error_its_errno_stands_for")
stay as they are.

New tests, all to exist before the change lands:

- kernel_proofs: the bounds of the table as pure functions of `usable`,
  each edge and no overflow, and the rule of step 6 over a books table,
  with a Kani harness over its inputs: a group never past `STAGE_GROUP`,
  all calls never past `STAGE_TOTAL`, open callers never past
  `STAGE_OPEN`, a full table admitting nothing, and every frame given back
  returning a slot to free.
- kernel_proofs glue: lengths and the capability rule of step 4 before
  either reservation, the stage after the records, `measure` called only
  from `MeasuredImage::of`, no other constructor of `MeasuredImage`, no read
  of `spec.elf` in the runner past that one call, the stage serving per
  `SERVE_UNIT` and yielding per `PIECE`, and the run zeroed before every
  free.
- capsule_attack, as a capsule that holds ProcessSpawn: five threads of one
  group staging at `STAGE_GROUP` side by side, the first admitted and the
  other four refused ENOMEM; and as an application that holds neither, an
  image of 16 MiB and one byte refused EINVAL and three threads at 16 MiB,
  the third refused ENOMEM. In each, the free frames return to their count
  before.
- A booted run of `go build` starting `compile.elf` as a child, a guest
  job of the implementation.

