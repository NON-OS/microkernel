# ADR 0006, plan: unit 7, the root of a child and the review

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design;
built: the library side of B, the runners open. The last two items open on the
[side](0006-clang-lld-image-bound-plan-side.md) page; the run is on the
[run](0006-clang-lld-image-bound-plan-side-run.md) and
[reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) pages, the probe
of the self-test entry on the
[probe](0006-clang-lld-image-bound-plan-side-probe.md) page.

## B. The root of a child, and when the library asks the tool form

Not trust path: the library chooses the form, the kernel decides
([`admits`](../src/security/local_build/start_rule.rs#L83 "admits")).
Built in both libraries: C in
[`spawn_form.c:105`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L105 "TOOL_FORM"),
Rust in [`form.rs:51`](../toolchain/nonos-std/sys/process/nonos/form.rs#L51 "unsigned").
What the runners pass is not built.

- **How the library knows.** A rooted process is refused every form but the
  tool form ([`start_rule.rs:97`](../src/security/local_build/start_rule.rs#L97 "rooted")).
  So before it starts a file with no certificate, the library asks
  `MkFileRoot` of its own pid with an empty buffer: 0 is not rooted
  ([`file_root.rs:49`](../src/syscall/microkernel/process/file_root.rs#L49 "return 0")),
  ERANGE is rooted
  ([`file_root.rs:51`](../src/syscall/microkernel/process/file_root.rs#L51 "ERRNO_RANGE")),
  else the errno of the start, no request made; with no IPC (`MkCapCheck`)
  it asks nothing. No variable, no auxv entry, no new call; a rooted local
  build asks the tool form too, and `admits` refuses it EPERM.
- **The root is the working directory of the child.** In C, `m.cwd` after
  the file actions
  ([`spawn.c:303`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L303 "getcwd"),
  [`spawn.c:226`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L226 "NONOS_SPAWN_CHDIR")).
  Rooted, with a certificate read of ENOENT
  ([`spawn_form.c:94`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L94 "read_all")),
  it sends `<base>.elf` or else the file at the path, no certificate or
  trailer, the root in the manifest field, the local ceiling bits it holds
  as caps, and
  [`TOOL_FORM`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")
  beside the routes. Not rooted, ENOENT stays the answer. Rust std
  [`read`](../toolchain/nonos-std/sys/process/nonos/program.rs#L82 "read")
  takes the same order: a certificate is the signed form; else rooted is
  the tool form, root by
  [`file_root`](../toolchain/nonos-std/sys/process/nonos/program.rs#L67 "file_root")
  (`NONOS_FILE_ROOT` as the child sees it, else its working directory),
  caps by [`caps`](../toolchain/nonos-std/sys/pal/nonos/local_spawn.rs#L68 "caps"),
  no `MkLocalSign`; else LocalSign is the local form; else the copy form.
  The choice is pure, in a new `nonos/form.rs`;
  [`spawn.rs:58`](../toolchain/nonos-std/sys/process/nonos/spawn.rs#L58 "route")
  adds `TOOL_FORM` to the word.
- **The Go port.** Its start of a child takes the same rooted test, the
  root `cmd.Dir`, and makes no resend; go-test itself takes the start rule
  of the [run](0006-clang-lld-image-bound-plan-side-run.md) page, A2
  ([Go](0006-clang-lld-image-bound-go.md)).
- **What the runners pass.** cc-test makes `<run>/child/<k>` for run step k,
  copies in the files the step names, and adds
  `posix_spawn_file_actions_addchdir_np` with that absolute path before
  [`posix_spawn`](../userland/nonos_llvm/cc/steps_run.c#L43 "posix_spawn");
  the image stays under `<run>/tool/`, read in the tool.
  rustc-test gives each test program `current_dir` at `<run>/child/<k>`
  ([`steps.rs:24`](../userland/nonos_rustc/drive/steps.rs#L24 "Command::new"),
  [`steps.rs:96`](../userland/nonos_rustc/drive/steps.rs#L96 "Command::new")).
  cargo, in the process of rustc-test
  ([cargo](0006-clang-lld-image-bound-cargo.md)), starts a build script
  with `NONOS_FILE_ROOT` at its unit directory, `<run>/child/<unit>`. The
  variable only names the root to ask: the kernel refuses EINVAL one not
  strictly below `<run>/child/` ([route](0006-clang-lld-image-bound-plan-route.md), step 1).
  Every form that roots a child holds step 1 strictly ([`child_root`](../src/security/local_build/child_root.rs#L42 "child_root")), the Go named-image
  form included. Siblings below `<run>/child/` are kept apart by the
  runner, not the kernel.
- **No resend.** A refused request with `TOOL_FORM` is not made again: the
  resend without routes
  ([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL"))
  clears the whole word, the form bit too, and would ask the copy form.
  EINVAL, EPERM and EAGAIN are returned as they come, and EACCES, no
  enrolled local root, is not turned into the ENOEXEC of a signed file
  ([`spawn_form.c:119`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L119 "ENOEXEC")).
  Rust std resends nothing
  ([`form.rs:76`](../toolchain/nonos-std/sys/process/nonos/form.rs#L76 "ask")).
- **Tests that fail on main.** Fake `tool_form_tests.c`: rooted, no
  certificate, one `MkProcSpawn` with bit 9 and the chdir path as root,
  an EINVAL made once; not rooted, no bit; a `MkFileRoot` error returned,
  no request; no IPC, no `MkFileRoot`. `form_tests.rs` in `std_pal_proofs`.
  `reverts.py`, each caught: the resend, the rooted test dropped, the
  parent directory as root, EACCES as ENOEXEC. Built: the C entries are in
  `reverts_spawn.py`, with the form bit, the caps, the IPC test and a
  `MkFileRoot` error read as not rooted.

## The guest job of the run

GUEST JOB of unit 8 for the
[run](0006-clang-lld-image-bound-plan-side-run.md) page, a development
image with `nonos-capsule-cc-test` and `nonos-capsule-rustc-test` after
units 1 to 8, both steps files as rewritten: the Terminal runs `cc-test` twice and `rustc-test` twice;
expected each run one `SUMMARY` line, crash count 0, the same counts in
both runs of a tool, no `the run directory was not made` line. Then
`cc-test`, stopped by Ctrl-C after its first `RUN` line (SIGINT,
[`interrupt.rs:42`](../userland/capsule_terminal/src/event/interrupt.rs#L42 "SIGINT")), and `cc-test`
again: one `[VFS] run reclaim /tmp/cc 1` line before the first `RUN`
line of that run, and none after a run that ended by `SUMMARY`. Then
`cc-test resume` and `rustc-test resume` each print the usage line.

## What the security review must check

1. The vfs reclaim ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md)):
   its four rules, `m < n` alone, and that it rests on step 1 of the
   route, unit 8.
2. The probe and `--dev` ([probe](0006-clang-lld-image-bound-plan-side-probe.md)):
   fixed arguments, outside `libc.a`, in cc-test alone; exactly two names
   more, held instruction for instruction.
3. The tool form (B): no path clears `TOOL_FORM` after a refusal.
4. The start ([run](0006-clang-lld-image-bound-plan-side-run.md), A2): no
   `MkFileRoot` without IPC; a start header refused to every tool start,
   after empty words are dropped (built, see the run page).

## Open

Where cargo lays the sources and `OUT_DIR` of a unit inside its unit
directory belongs to the unit that puts cargo in the process. Conditions 2
and 3 are met only once the review accepts these four pages.
