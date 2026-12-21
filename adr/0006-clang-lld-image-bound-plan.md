# ADR 0006, plan: the conditions left, by unit

**Status:** accepted with [conditions](0006-clang-lld-image-bound-plan-conditions.md),
2026-12-13, after the security review of the second revision. Part of
[ADR 0006](0006-clang-lld-image-bound.md), accepted with conditions after
the third security review. Nothing on this page or
the pages under it is built, save the start header refusal of unit 7 and unit 8. Every test is named as it would be written;
none has run. A host test is a prediction of what a booted kernel does,
not a claim that it does.

| Page | What it holds |
|---|---|
| this page | what is on main, the code each unit starts from, the order, which units are trust path |
| [mark](0006-clang-lld-image-bound-plan-mark.md) | unit 1: the predicates, the record of a start, the kernel tool trees, the signed peer list of a tool program, the data volume (T2) |
| [rule](0006-clang-lld-image-bound-plan-rule.md) | unit 2: the start rule at every call site |
| [run](0006-clang-lld-image-bound-plan-run.md) | unit 3: the tool mark, the parent that may start a tool, the self-test, the root of a run |
| [sign](0006-clang-lld-image-bound-plan-sign.md) | unit 4a: the LocalSign holder token (T4) and how it travels |
| [hold](0006-clang-lld-image-bound-plan-hold.md) | unit 4a: the holder kind recorded, the parent rule it adds, the scripted Terminal builds |
| [hold pin](0006-clang-lld-image-bound-plan-hold-pin.md) | unit 4a: the source pin of the holder token, its files, tests and reverts |
| [mask](0006-clang-lld-image-bound-plan-mask.md) | unit 4b: the mask of the install words, `tool_namespace`, the `MkLocalSign` refusals |
| [mask tests](0006-clang-lld-image-bound-plan-mask-tests.md) | unit 4b: its files, tests and reverts, and the booted case of spawn_proof |
| [entry](0006-clang-lld-image-bound-plan-entry.md) | unit 5: the registry entry of the two tools and its checks |
| [entry tests](0006-clang-lld-image-bound-plan-entry-tests.md) | unit 5: its files, tests and reverts |
| [release mask](0006-clang-lld-image-bound-plan-release-mask.md) | units 4b and 5: the release strip of the install mask, on every route; the text checks as a second line |
| [tree](0006-clang-lld-image-bound-plan-tree.md) | units 6 and 7: the tool trees of vfs and the names check (T1), the tool side of a run |
| [tree tests](0006-clang-lld-image-bound-plan-tree-tests.md) | unit 6: its files, tests and reverts, and the answers to the review of the tree page |
| [tree list](0006-clang-lld-image-bound-plan-tree-list.md) | unit 6: a listing by whole component, the finding of the review it fixes, its tests and reverts |
| [tree children](0006-clang-lld-image-bound-plan-tree-children.md) | after unit 6: the children of a directory a page at a time, for the readdir a rooted run was refused, its tests and reverts |
| [side](0006-clang-lld-image-bound-plan-side.md) | unit 7: the self-test moved to its own file, the answers the rest of the unit waits for, the two runs of the self-test entry |
| [side run](0006-clang-lld-image-bound-plan-side-run.md) | unit 7, reviewed: `resume` dropped, the exclusive create of a run, a start header refused to a tool (built), who removes a run (conditions 2 and 3) |
| [side reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) | unit 7, built in vfs: vfs removes the ended runs of a tree at the create of the next, and why only ended ones |
| [side reclaim, built](0006-clang-lld-image-bound-plan-side-reclaim-built.md) | unit 7: the tests, reverts, built lines and open items of the vfs reclaim |
| [side child](0006-clang-lld-image-bound-plan-side-child.md) | unit 7, for review: the root of a child, the tool form in both libraries and the child directories of both runners (built), what the review checks |
| [side child, built](0006-clang-lld-image-bound-plan-side-child-built.md) | unit 7: the tests and reverts of the tool form and of the child directories |
| [side probe](0006-clang-lld-image-bound-plan-side-probe.md) | unit 7, built, for review: the dev probe of the C library, the `--dev` check of cc-test, the two runs of the self-test entry |
| [side probe, built](0006-clang-lld-image-bound-plan-side-probe-built.md) | unit 7: the files, tests, reverts and open items of the probe |
| [route](0006-clang-lld-image-bound-plan-route.md) | unit 8: the start a tool makes |
| [route, built](0006-clang-lld-image-bound-plan-route-built.md) | unit 8: the root of a child held strictly, the two steps, the line, the tests, reverts and open items |
| [route, place](0006-clang-lld-image-bound-plan-route-place.md) | unit 8: the place and the bytes of a spawn given back by the teardown of a killed thread; a full place table |
| [store](0006-clang-lld-image-bound-plan-store.md) | unit 9, not ready: the start route of a tool program over `ELF_MAX` |
| [go run](0006-clang-lld-image-bound-go-run.md) | the go tool of the [go](0006-clang-lld-image-bound-go.md) page: the changes its review asked, before units G2 to G4 |
| [go runner](0006-clang-lld-image-bound-go-runner.md) | unit G4: the named arm of `MkProcSpawn` on a development kernel, the rooted start of the Go library, the runner of go-test |
| [go runner starts](0006-clang-lld-image-bound-go-runner-starts.md) | unit G4: no start but a tool by name once the runner admits a run, and why the kernel does not refuse it |
| [go runner tests](0006-clang-lld-image-bound-go-runner-tests.md) | unit G4: its tests, reverts and open items |
| [amend](0006-clang-lld-image-bound-plan-amend.md) | the departures from the accepted pages, the release image, the tests by unit |
| [answers](0006-clang-lld-image-bound-plan-answers.md) | each item of the review of this plan and where it is answered |
| [conditions](0006-clang-lld-image-bound-plan-conditions.md) | the conditions of the acceptance, by the unit they come before |

## On main

T5 and T3 are built. `TOOL_FORM`, bit 9 of the reserved word
([`form.rs:30`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")),
is masked out of the word the routes are read from
([`form.rs:73`](../src/syscall/microkernel/proc_spawn/form.rs#L73 "routes_word")),
a malformed tool form is EINVAL
([`form.rs:40`](../src/syscall/microkernel/proc_spawn/form.rs#L40 "tool_form")),
and a well-formed one goes to the arm of unit 8
([`tool.rs:44`](../src/syscall/microkernel/proc_spawn/tool.rs#L44 "start")), admitted on a development kernel, EPERM with one line on a release kernel,
all before the hold
([`call.rs:78`](../src/syscall/microkernel/proc_spawn/call.rs#L78 "hold")).
rustc-test refuses the link steering of T3 before rustc runs
([`cargo_rustc.rs:48`](../userland/nonos_rustc/drive/cargo_rustc.rs#L48 "line")).

## Why a store route

Every image a call takes from user memory is copied by
[`read_blob`](../src/syscall/microkernel/capsule_load/copy.rs#L72 "read_blob"),
which refuses one over
[`ELF_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"),
16 777 216 bytes, EINVAL: the signed form
([`call.rs:98`](../src/syscall/microkernel/proc_spawn/call.rs#L98 "read_blob")),
the local and release forms
([`local.rs:57`](../src/syscall/microkernel/proc_spawn/local.rs#L57 "read_blob"))
and `MkCapsuleLoad`
([`handle.rs:69`](../src/syscall/microkernel/capsule_load/handle.rs#L69 "read_blob")).
The store read path is the installer: it reads the four files of
`/capsules/<name>`
([`load_by_name.rs:62`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L62 "Artifacts::read")),
each held to
[`MAX_ARTIFACT`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L28 "MAX_ARTIFACT"),
16 MiB, and hands them to `MkCapsuleLoad` with the sender as parent
([`load_by_name.rs:73`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L73 "capsule_load")).

A tool linked into a development kernel never passes `read_blob`
([`spec.rs:98`](../src/userspace/tool_capsules/spec.rs#L98 "spawn_with_args"));
it meets the span of the loader,
[`IMAGE_PAGES_MAX`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX"),
256 MiB, and the kernel file a boot slot reads,
[`MAX_KERNEL_FILE`](../src/security/boot/slots/read.rs#L37 "MAX_KERNEL_FILE"),
256 MiB. The sizes given for the stripped builds, clang 76.9 MB, ld.lld
53.4 MB and cc-test 125.9 MB, are not checked by this plan; a unit that
leans on them measures them again. On those sizes cc-test alone fits the
kernel file; cc-test with rustc-test, expected near the span
([rustc](0006-clang-lld-image-bound-rustc.md)), does not, and clang and
ld.lld as programs of the store meet the 16 MiB of both the installer and
the kernel. Unit 9 is the route that would start such a program from the
store; it is not ready ([store](0006-clang-lld-image-bound-plan-store.md)).
`ELF_MAX` stays as it is for every other call.

## Order and trust path

| Unit | What | Trust path | Needs |
|---|---|---|---|
| 1 | `rooted`, the `LocalHold` record, the kernel `TOOL_TREES`, the signed peer list of a tool program, T2 in the three data calls | yes | none |
| 2 | `start_rule::admits` on the root, in every form of `sys_proc_spawn`, for the caller and the attributed parent of every load, in `sys_tool_run` | yes | 1 |
| 3 | `tool`, `started_by` and the tool column of `admits`, `Start` and `ToolStart`, `tool_parent::holds` with no SpawnWindow waiver, the self-test rule, the run root, `narrow_root` rule 3, `TOOL_CHILDREN` against the attributed parent | yes | 1, 2 |
| 4a | T4: `LocalSignHolder`, its four call sites, the holder kind recorded, `holds` admitting the Terminal holder alone | yes | 3 |
| 4b | the mask of the three install words, `tool_namespace` on every install path, the `MkLocalSign` refusals | yes | 4a |
| 5 | `tool_start_caps` on the two entries, `check_tool_start_caps.py`, `cap_audit_local_sign.py`, `test_cc_test_unregistered.py` | yes | 4b |
| 6 | T1: tool trees in vfs, sender 0 held to the named root, the names check | yes | 3, 5 |
| 7 | the tool side: exclusive create of the run, roots of the children, no resend in the C library; the self-test entry and `selftest.mark` | the self-test entry alone | 5, 6 |
| 8 | the tool form admitted: copy, measure, local admission with no tag, `[TOOL-START]`, start; steps `run.preplant`, `run.plant`, `run.child` | yes | 1 to 7 |
| 9 | the store route of a tool program over `ELF_MAX`; **not ready** | yes | 8, ADR 0004 C0 to C4, and an amendment of the ADR 0006 record, reviewed |

Units 1 to 7 each kept the tool form EPERM on every build. From unit 8 a
release kernel still answers [`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L83 "refused");
a development kernel admits it (route built page). Each unit is one commit of at most
about 400 lines of change, lands with its tests, and names in its body
each revert its tests catch. A unit that rests on a departure from an
accepted page ([amend](0006-clang-lld-image-bound-plan-amend.md)) does
not land before the review accepts that departure.
