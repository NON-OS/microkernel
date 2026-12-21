# ADR 0004: the proofs and tests a staged spawn changes

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. A
condition number in the table below names a condition of the first
[review](0004-spawn-image-staged-in-frames-review.md); the tests of the
conditions of the second security review are on the
[third review](0004-spawn-image-staged-in-frames-review-3.md) page, and
those of the conditions C0 to C4 of the third security review on the
[fourth review](0004-spawn-image-staged-in-frames-review-4.md) page. Every
test exists and passes before the change it proves lands; a booted test
is a guest job of the implementation. A test of the first release stages
through the installer; one of a later record names the call it moves.

## Tests that change

- `kernel_proofs/src/artifact_bounds/tests.rs`:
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
  [`copy_flood.rs:35`](../userland/capsule_attack/src/copy_flood.rs#L35 "ELF"),
  [`artifacts.rs:32`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L32 "MAX_ARTIFACT"),
  [`fixtures.rs:22`](../userland/installer_proofs/tests/support/fixtures.rs#L22 "MAX_ARTIFACT")
  and [`spawn.py:35`](../tools/nonos_go_probe/spawn.py#L35 "ELF_MAX").
  `copy_flood.rs` stays at 16 MiB as the open bound and gains a case past it.

Two refusals are new: EAGAIN for the rate of open callers and ENOMEM
where the books or a share refuse. No existing errno changes, so
[`an_image_the_loader_refuses_is_enoexec_and_a_refused_tag_stays_eacces`](../userland/kernel_proofs/src/process/local_build/refusal_tests.rs#L33 "an_image_the_loader_refuses_is_enoexec_and_a_refused_tag_stays_eacces")
and [`a_line_covers_every_load_error_its_errno_stands_for`](../userland/std_pal_proofs/src/refusal_arms_tests.rs#L50 "a_line_covers_every_load_error_its_errno_stands_for")
stay as they are.

## New tests, by condition

Each crate is under `userland/`; the benchmark is a kernel file under `src/`.

| Cond. | New file | What it proves |
|---|---|---|
| 1 | `kernel_proofs/src/stage_books/own_tests.rs` | explored on the host, not Kani ([books](0004-spawn-image-staged-in-frames-books-run.md#not-built-and-what-the-tests-are)): every interleaving of `finish`, `orphan` and `step_dying` over one entry zeroes and frees each run once and returns every count to 0 |
| 1 | `capsule_spawn_proof/src/stage_kill.rs` | a test capsule holding SpawnBroker on a development image, two threads: A stages through `MkCapsuleLoad`, B ends the group while A yields; after the reap and the drain the `[STAGE] idle` line shows the free count of before and entries 0. 100 rounds on an SMP guest (adapted, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 1 | `capsule_attack/src/stage_kill.rs` | the later record: the same for an application staging 16 MiB through `MkCapsuleVerify` (adapted, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 2 | `kernel_proofs/src/stage_books/reserve_tests.rs` | every sequence of claims, promises, takes, ordinary takes and frees over small counts, and a Kani proof of the rule (`reserve_kani.rs`): no claim and no promise is admitted unless `FRAME_RESERVE` stays free beyond every promise |
| 2 | `capsule_spawn_proof/src/stage_reserve.rs` | with free brought to `FRAME_RESERVE` + 8 191 by anonymous memory of its own, three child groups stage 4 096 pages each: at most one admitted, the rest ENOMEM, and the `low_water` line never under `FRAME_RESERVE` (adapted, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 3 | `kernel_proofs/src/phys_word_scan_tests.rs` | the word scan finds the run the bit scan finds on every map of a generated set; the counter equals `count_free_bits` after every step |
| 3 | kernel `sys/bench/suite/stage_masked.rs` | boot benchmark: each stretch of the table of the alloc page within its row on the 64 GiB guest (adapted, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 3 | `capsule_attack/src/stage_rate.rs` | nine loads of one page in one second charged to one account: the ninth EAGAIN, in each class (adapted, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 4 | `kernel_proofs/src/stage_books/share_tests.rs` | on the host, not Kani: a class never draws from another share or entry, for every `usable` |
| 4 | `capsule_spawn_proof/src/stage_share.rs` | a ProcessSpawn capsule fills the spawn share with child groups; a load for a launcher still stages at the broker bound and returns a pid, and a load for an open application still stages 16 MiB (not written, [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)) |
| 5 | `kernel_proofs/src/artifact_bounds/measured_tests.rs` | glue: `measure` called only in `image/measured.rs`; `MeasuredImage` built only there; `answer_digest` called only from `local_verify.rs`; each caller of the checks page table changed as listed |
| 6 | `kernel_proofs/src/artifact_bounds/order_tests.rs` | glue: in every handler of `MkProcSpawn` and `MkCapsuleLoad`, the stage call comes after `child_limits::check`, and on the signed form after the manifest decode, the slot, the names and the bound |
| 7 | `kernel_proofs/src/stage_books/zero_tests.rs` | an EFAULT at a unit in the middle: every page of the run zero before the free, on both release paths |
| 7 | `kernel_proofs/src/stage_books/quarantine_tests.rs` | a free answered `Kept`, `DoubleFree` or `RangeBeyondManaged`: the books back at 0, the line of the alloc page written, `STAGE_LOST` counted |
| all | `kernel_proofs/src/stage_books/bounds_tests.rs` | the bounds as pure functions of `usable`, each edge, no overflow |

In the first release no application thread stages, so the kill of a
staging thread is tested where the installer stages for it: the booted
`capsule_attack/src/stage_parent_kill.rs` of C4 (fourth review page).
`capsule_attack/src/stage_selfkill.rs` stays as the test of the later
record that lets an application thread stage.

A booted run of the Terminal starting `compile.elf` through the installer
is the guest job that shows the broker class end to end
([installer](0004-spawn-image-staged-in-frames-installer.md)).

The booted tests as built for the first release, where each is adapted to
the route that stages in it, are on the
[booted tests](0004-spawn-image-staged-in-frames-tests-booted.md) page.
