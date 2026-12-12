# ADR 0006, plan: the review of the plan and where each item is answered

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only. The security review of the first plan asked for nine changes and
kept sixteen findings. This page names, for each, the unit and the page
that answers it.

## The nine changes

| Change | Answer | Page |
|---|---|---|
| 1, every load with a rooted attributed parent | `admits` on the attested parent before the hold of every load; `holds` on every load that makes a `ToolStart`; `TOOL_CHILDREN` read on the pid `check` counts; the signed peer list of a tool namespace on every kernel, the store manifests included | [rule](0006-clang-lld-image-bound-plan-rule.md), [run](0006-clang-lld-image-bound-plan-run.md), [mark](0006-clang-lld-image-bound-plan-mark.md), [store](0006-clang-lld-image-bound-plan-store.md) |
| 2, a holder that compiles | constructors `pub(in crate::userspace)`, the common ancestor of the three callers; what the type guarantees and what only the glue test does; three constructors, four call sites, one count | [sign](0006-clang-lld-image-bound-plan-sign.md), [hold](0006-clang-lld-image-bound-plan-hold.md) |
| 3, the writer of `tool_namespace` | `Preflighted::record` for every verified spawn, `copy.rs` from `Admitted`, `local_finish.rs` false; test and reverts | [mask](0006-clang-lld-image-bound-plan-mask.md) |
| 4, the kernel `TOOL_TREES` | unit 1 | [mark](0006-clang-lld-image-bound-plan-mark.md) |
| 5, spawn_proof | `holds` admits the Terminal holder alone; `tool_parent_tests.rs`, `tool_sign.rs` | [hold](0006-clang-lld-image-bound-plan-hold.md), [mask](0006-clang-lld-image-bound-plan-mask.md) |
| 6, every required test in a unit | the table of tests by unit | [amend](0006-clang-lld-image-bound-plan-amend.md) |
| 7, the self-test rule | `StartedBy::Kernel` named only in `run_embedded_for_kernel`; LocalSign and ProcessSpawn kept for a Caller start alone; a revert for each | [run](0006-clang-lld-image-bound-plan-run.md), [mask](0006-clang-lld-image-bound-plan-mask.md) |
| 8, the grant bound and the declared word | the mask clears caps and envelope before the workbench rule; a Kani case over all three words and `grant_decision` | [mask](0006-clang-lld-image-bound-plan-mask.md) |
| 9, the smaller gaps | as the findings below | below |

## The findings

| Finding | Answer | Page |
|---|---|---|
| 1 (F1, M3), the installer bypass | change 1 | rule, mark |
| 2 (M1), `pub(in path)` | change 2 | sign |
| 3 (M2), `tool_namespace` | change 3 | mask |
| 4 (M6), unit order | change 4; the order table | mark, [index](0006-clang-lld-image-bound-plan.md) |
| 5 (M5), tests in no unit | change 6 | amend |
| 6 (M4, F6), spawn_proof | change 5 | hold |
| 7 (F4, m1), the self-test | change 7 | run |
| 8 (F2), the grant bound | change 8 | mask |
| 9 (F3), unit 9 checks the parent late | the amendment list of unit 9 | store |
| 10 (F5), the caps of a baked store manifest | the amendment list of unit 9 | store |
| 11 (m2), the call in `sys_proc_spawn` | one call after the `None` arm, before the `Some(true)` arm and the hold, for every form | rule |
| 12 (m3, F7), files and how the holder travels | `spawn_role` with a third argument, the terminal run passing `None`, `spawn_next_held` so no `InstanceSpawn` changes, neither `Clone` nor `Copy`; `copy.rs`, `local_finish.rs`, `verified.rs`, `params.rs` in the lists; unit 4 split into 4a and 4b | sign, mask, run |
| 13 (m4), how the mask learns of a tool | a `MaskIn` argument from the start and the gate, no record read; a revert | mask |
| 14 (m6), departures | one list, one treatment | amend |
| 15 (m7), tests with no file; the release image | `spawn_bounds/tests.rs`, the two `host.sh`; the release section names every check | run, tree, amend |
| 16 (m5), the store route | the amendment list of unit 9 | store |

## The review of this revision

| Finding | Answer | Page |
|---|---|---|
| 1, the holder kind decides unprotected | `MaskIn.holder` takes `&LocalSignHolder`; `LocalHold.sign_holder` is a `HeldSign` made only from a token, neither `Clone` nor `Copy`; glue and reverts for the kind, the writer and the two token-less callers | sign, hold, mask |
| 2, the peer rule placed between the two returns | the whole order in a pure `tool_peers::decide`, called first in `peers`; a case of a signed `vfs_pool installer`; the revert of the rule on listless manifests alone | mark |
| 3, no tool starts unattended | narrowed: `holds` admits by spawn site; the assumption that a person drives the Terminal, and `check_tool_terminal.py` with a `config.nix` assert keeping the scripted Terminal builds apart from the tool features | hold, amend (A6) |
| 4, three keys for a tool | a `ToolStart` whose tree is not `tree_of` the verified namespace is refused before install, `SpawnError::ToolNamespace` | run |
| 5, the holder passed by reference | stated: `InstallParams` borrows the `Start` that holds it | sign |
| 6, the count of `InstanceSpawn` files | 12 other than the Terminal | sign |
