# ADR 0006, plan: unit 8, the tool form admitted, built

Part of the [route](0006-clang-lld-image-bound-plan-route.md) page: what
is built, the order of the answers, the tests, the reverts and what is
open. A host test is a prediction of what a booted kernel does, not a
claim that it does.

## Built

- The root of a child:
  [`child_root.rs:42`](../src/security/local_build/child_root.rs#L42 "child_root")
  normalizes the run of the caller and the asked root, then takes the
  root only one whole component or more below `<run>/child`. `<run>`,
  `<run>/child`, `<run>/child/.` and `<run>/child/k/..` are EINVAL. A
  caller with no root, or with the whole store, roots no child; a root
  with a byte that is not printable ASCII, a space or `=` is EINVAL
  ([`child_root.rs:55`](../src/security/local_build/child_root.rs#L55 "is_ascii_graphic")),
  as the root is printed in the line. The caller takes the normalized
  root, never the asked bytes.
- Step 1, before the hold:
  [`step_one`](../src/security/local_build/tool_admit.rs#L53 "step_one")
  answers the live children (EAGAIN), the caps (EPERM), the bound of the
  root (EINVAL), the read of the root (its errno), then the root
  (EINVAL), and reads the root only past the caps.
- The arm: on a development kernel
  [`tool.rs:44`](../src/syscall/microkernel/proc_spawn/tool.rs#L44 "start")
  runs step 1, the hold, one copy of the arguments and of the image, then
  [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs:95`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs#L95 "spawn_tool_child").
  A release kernel keeps
  [`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L83 "refused"),
  EPERM, and compiles nothing of the admission.
- The second step, after the copies, which yield:
  [`step_two`](../src/security/local_build/tool_again.rs#L70 "step_two")
  asks again whether the caller is the attested parent, the start rule,
  the live children, and whether the run it holds now is the run of step
  1 (a pid ended and handed out again meanwhile holds another, EPERM);
  then holds the root strictly below that run again
  ([`tool_again.rs:86`](../src/security/local_build/tool_again.rs#L86 "ok_or(EINVAL)"),
  EINVAL), the developer authority (EACCES), the caps with the console
  grants inside `LOCAL_CEILING` and the caller (EPERM), and takes the
  tool tree the install recorded from the signed namespace, which must
  hold the run
  ([`src/security/local_build/tool_again.rs:100`](../src/security/local_build/tool_again.rs#L100 "live.tree()"),
  EPERM). The child starts at that root, by
  [`start_at`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L94 "start_at"),
  never at a root read a third time or held by `narrow_root`.
- The place: step 1 counts the live children and the places held for the
  same parent and holds one more under one lock
  ([`reserve`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs#L75 "reserve")),
  kept until the start returns; the second step asks the bound again
  counting the other places alone. Every form holds its place so, and two
  threads of one tool never pass on one count. The teardown of a thread
  killed meanwhile gives its place and its bytes back
  ([place](0006-clang-lld-image-bound-plan-route-place.md) page).
- The line, before the start:
  [`src/security/local_build/tool_again.rs:108`](../src/security/local_build/tool_again.rs#L108 "tool_line")
  prints `[TOOL-START] tool=T pid=P measurement=M caps=C root=R`, the
  root last; with no space and no `=` in it, it forges no field.
- The named rule holds the root by the same rule, between the form word
  and the name
  ([`named_rule.rs:122`](../src/security/local_build/named_rule.rs#L122 "child_root")),
  so a bad root is EINVAL before a name is looked up (C1 of the
  [go run](0006-clang-lld-image-bound-go-run.md) page). The named route
  itself stays ungranted.

## Order of the answers

| # | Where | Answer |
|---|---|---|
| 1 | the request read | EFAULT |
| 2 | the named bit of the routes word | EPERM |
| 3 | the stdio routes; a release form with a certificate | EINVAL |
| 4 | the tool form word | EINVAL |
| 5 | the start rule | EPERM, one `[CAP-DENY] start` line |
| 6 | step 1: live children or depth; a full place table | EAGAIN, one `[SPAWN-LIMIT]` line naming which |
| 7 | step 1: caps past the ceiling or the caller | EPERM, one line |
| 8 | step 1: the bound and the read of the root | EINVAL, EFAULT |
| 9 | step 1: the root | EINVAL |
| 10 | the hold, the copies | as `hold` and `read_blob` answer |
| 11 | second step: parent, start rule, limits, run, root | EPERM, EPERM, EAGAIN, EPERM, EINVAL |
| 12 | second step: authority, caps, tree | EACCES, EPERM, EPERM |
| 13 | the line, then the start | as the local form maps a load error |

## Tests and reverts

- `kernel_proofs/src/process/tool_route/`, plain and with
  `--features nonos-dev-attest`: the root rule over one table of cases
  (`child_root_tests.rs`, `root_cases.rs`), step 1 in its order
  (`tool_admit_tests.rs`), the second step over a fake process table that
  logs each read (`tool_again_tests.rs`), the line (`tool_line_tests.rs`),
  the named rule on the same table (`named_root_tests.rs`), and the call
  sites (`tool_grant_glue_tests.rs`, `tool_child_glue_tests.rs`); the
  root and tree of the second step (`tool_again_root_tests.rs`), and the
  place, with sixteen threads at once (`spawn_bounds/pending_*tests.rs`).
- Reverts caught, each planted alone: the root test as `inside_root` of
  `<run>/child` or of `<run>`; no separator after `child`; no
  normalization; a sibling run taken; a caller with no root read as the
  whole store; no control byte test, or NUL alone; a space, `=` or a
  byte past ASCII admitted, or the test of before; the asked bytes
  returned; the root before the limits or the caps; the root read first;
  a read error made EINVAL; the bound of the root dropped, off by one, or
  raised; the tree of a run by prefix; in the named rule the root step
  dropped, after the name, without its length, or as `inside_root`; in
  the second step the run compare dropped, made on the raw run, or after
  the authority, the whole store taken as the run, limits before the
  start rule, the parent test dropped, EPERM for no authority, no caps
  read as all, the grants left out, the tree of the run read again; the
  root printed before the caps or the measurement; and in the glue the arm
  before the start rule, step 1 after the hold, a second copy of the
  image, the line after the start, the grants left out, the release body
  admitting, the asserts dropped; the root not held again, the tree off
  the path, the places not counted or not given back; and those of the
  place page.

## Open

- The booted guest jobs of the route page (`run.line`, `run.root`,
  `run.routes`, `run.preplant`, `run.plant`, `run.child` of
  `cc-test.steps`) and the probe answers of the side probe page: run time.
- The grant of the named route, its pack, its image and its line: G3, G4.
