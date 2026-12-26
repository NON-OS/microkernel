# ADR 0006, plan: departures from the accepted pages, the release image, the tests

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built.

## Departures

Each departure below is an amendment of the accepted page it names. All
of them are treated alike: each is put to the review of this plan, and no
unit that rests on one lands before the review accepts it. Unit 9 rests
on a larger one, a second source of the tool mark, and waits besides on
ADR 0004 ([store](0006-clang-lld-image-bound-plan-store.md)).

| Id | Accepted page and wording | The plan | Unit |
|---|---|---|---|
| A1 | [routes](0006-clang-lld-image-bound-routes.md): the mark written from a field `tool_root` of the spec | `ToolStart` in a `Start` beside the spec, carried by `InstallParams`: 154 files build the spec | 3 |
| A2 | routes, T4 of the fourth review: the holder made at three spawn calls | three constructors at four call sites: the boot Terminal and its windows are two spawns | 4a |
| A3 | routes and [start](0006-clang-lld-image-bound-start.md): `admits(form, rooted, tool, started_by)` | `admits(form, rooted)` in unit 2, the tool form refused to all; unit 3, which writes the tool mark, adds `tool`, `started_by` and a fifth argument, `caps`, so the tool form tests ProcessSpawn and LocalSign by bit | 2, 3 |
| A4 | start: `tool_sign.rs`, a tool pid and its second thread calling `MkLocalSign` get EPERM | a call outside the declared word ends the caller with SIGSYS, status 159, by the existing rule ([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")), so a process the mask took LocalSign from is ended, not answered EPERM; EPERM comes only from the handler refusal of a process that holds the bit ([`local_sign.rs:28`](../src/syscall/microkernel/local_sign.rs#L28 "refused")). spawn_proof can start no tool (A6), so `tool_sign.rs` checks its `MkToolRun` of a tool and its rooted child with a second thread, taking EPERM or that end; the tool pid case is the step `run.routes` and `selftest.mark` | 4b |
| A5 | routes: `test_cc_test_unregistered.py`, the Terminal starts a dev-sealed cc-test by the signed form | it does until unit 6; from unit 6 the names check makes that start EPERM, as `run.preplant` of the [root](0006-clang-lld-image-bound-root.md) page reads, and the test records it; the bits are held by `mask_tests.rs` | 5, 6 |
| A6 | start and routes: a tool started by the person through `MkToolRun` | `holds` admits a parent installed with the Terminal holder alone, by spawn site: spawn_proof starts no tool. That a person drives the Terminal is an assumption; `check_tool_terminal.py` keeps the scripted Terminal builds apart from the tool features ([hold](0006-clang-lld-image-bound-plan-hold.md)) | 4a |
| A7 | routes: nothing on the peers of a tool program | a manifest of a tool namespace carries a signed peer list equal to `LOCAL_PEERS`, on every kernel | 1 |
| A8 | routes, T4: one function per holder, visible only to the module of its spawn call | the three constructors `pub(in crate::userspace)`, the common ancestor of their callers; the glue test of the hold page pins each to its call sites ([sign](0006-clang-lld-image-bound-plan-sign.md)) | 4a |
| A9 | routes: LocalSign installed for a spec with `tool_root`, a registered tool | the mask clears LocalSign, and ProcessSpawn, for a tool the kernel starts, `StartedBy::Kernel`; a tool started by a caller keeps both on a development kernel ([mask](0006-clang-lld-image-bound-plan-mask.md)); without nonos-dev-attest every tool namespace loses both ([release mask](0006-clang-lld-image-bound-plan-release-mask.md)) | 4b |

The test of the attributed parent of a load (unit 2) is no departure: it
is the row of `MkCapsuleLoad` in the table of the routes page, enforced
where the load is attributed rather than on the caller alone.

## The release image

A release image starts no tool and grants no process a new capability.
The tool mark is written only for a registry entry of a tool tree, and
those compile only with `nonos-capsule-cc-test` or
`nonos-capsule-rustc-test`, which the build holds to development images
([`tools/nix/config.nix:362`](../tools/nix/config.nix#L362 "nonos-capsule-cc-test"));
the store table of unit 9 compiles to nothing without `nonos-dev-attest`;
the seal of [ADR 0007](0007-dev-set-scoped.md) packs no dev-only capsule.
These checks run on a release build, with no feature, each failing
closed:

- unit 1: the rooted check of the three data calls, and the peer rule of
  a tool namespace;
- unit 2: `admits` in every form of `sys_proc_spawn`, on the caller and
  the attributed parent of every load, and in `sys_tool_run`; it changes
  no answer today, since every rooted process is a local build, already
  refused;
- unit 3: `narrow_root` rule 3, EINVAL for a root in a tool tree, and
  `holds` for a name of a tool tree, so `MkToolRun` of `tool.cc-test` is
  EPERM where it was ENOENT;
- unit 4b: the mask of the three install words, and the `MkLocalSign`
  refusals of a caller that is rooted, of a tool namespace, or with no
  live record;
- unit 6: the tool trees, made by vfs at seed, so a path under `/tmp/cc`
  or `/tmp/rustc` is ENOENT to every release process, and the names check
  refuses the names of a tool tree, EPERM, on every route.

Each unit runs `cargo check` of the kernel with and without
`nonos-dev-attest`. A unit that finds a release process granted more, or
a release path opened, stops and is redesigned.

## Every test the accepted pages require, by unit

| Test | Unit |
|---|---|
| `tool_mark_tests.rs` | 1 (`rooted`), 3 (`tool`, `started_by`) |
| `tool_tree_tests.rs`, `tool_peer_tests.rs` (Kani), `check_tool_peers.py` | 1 |
| `start_glue_tests.rs` | 1 (data, thread), 3 (thread) |
| `start_glue_tool_tests.rs`, `start_glue_tree_tests.rs` | 3 (writes, self-test; the namespace, condition 6) |
| `start_glue_call_tests.rs` | 2 (call sites, condition 4) |
| `start_rule_tests.rs` (Kani) | 2 (rooted), 3 (the tool column) |
| `start_form_tests.rs`; `form_word_tests.rs`, on main, gains its glue | 2 |
| `tool_root_tests.rs` | 3 (roots), 6 (names) |
| `tool_parent_tests.rs` | 3 (bits), 4a (holder kind) |
| `kernel_proofs/src/spawn_bounds/tool_tests.rs`, beside `tests.rs` | 3 |
| `holder_tests.rs`, `holder_call_tests.rs`, `holder_record_tests.rs`, `holder_pin_tests.rs`, `holder_thread_tests.rs`, `check_tool_terminal.py`, `tool_terminal_lines.py` | 4a |
| `mask_tests.rs`, `mask_glue_tests.rs`, `mask_harness.rs` (Kani), `tool_namespace_tests.rs`, `capsule_spawn_proof/src/local_build/tool_sign.rs` | 4b |
| `tool_form_tests.rs` | 4b (`MkLocalSign`), 8 (the form) |
| `check_tool_start_caps.py`, `cap_audit_local_sign.py`, `test_cc_test_dev_caps.py`, `test_cc_test_unregistered.py` | 5 |
| `fs_proofs/src/vfs_tool_tree_tests.rs` | 6 |
| the fake case and its `reverts.py` entry, a case in each `host.sh`, step `selftest.mark` | 7 |
| steps `run.line`, `run.root`, `run.routes`, `run.preplant`, `run.plant`, `run.child` | 8 |
| `store_tool_tests.rs`, a case of `test_dev_scope_store.py`, step `run.store` | 9 |

`ceiling_tests.rs` is on main, at
`userland/kernel_proofs/src/security/local_build_rules/`, and no unit
widens `LOCAL_CEILING`. `patches.sh` belongs to the
[cargo](0006-clang-lld-image-bound-cargo.md) page and to no unit here.
