# ADR 0006, plan: unit 7, the root of a child and the review

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design;
built: B, in both libraries and both runners. The last two items open on the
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
Rust in [`form.rs:52`](../toolchain/nonos-std/sys/process/nonos/form.rs#L52 "unsigned").
Built in the runners: C in
[`child.c:47`](../userland/nonos_llvm/cc/child.c#L47 "cc_test_child"),
Rust in [`userland/nonos_rustc/drive/run.rs:75`](../userland/nonos_rustc/drive/run.rs#L75 "in_child").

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
- **The root is `NONOS_FILE_ROOT` of the child, else its working
  directory.** In C, the first `NONOS_FILE_ROOT` of the environment the
  child is given, made absolute against the working directory of the
  parent, one that does not resolve the answer
  ([`spawn_root.c:36`](../userland/nonos_musl/overlay/src/nonos/spawn_root.c#L36 "FILE_ROOT_VAR")),
  else `m.cwd` after the file actions
  ([`spawn.c:274`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L274 "getcwd"),
  [`spawn.c:226`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L226 "NONOS_SPAWN_CHDIR")).
  rustc-test runs as a Linux program on the C library, so its build
  scripts take this route and reach their `OUT_DIR` beside `U/pkg`.
  Rooted, with a certificate read of ENOENT
  ([`spawn_form.c:94`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L94 "read_all")),
  it sends `<base>.elf` or else the file at the path, no certificate or
  trailer, the root in the manifest field, the local ceiling bits it holds
  as caps, and
  [`TOOL_FORM`](../src/syscall/microkernel/proc_spawn/form.rs#L30 "TOOL_FORM")
  beside the routes. Not rooted, ENOENT stays the answer. Rust std
  [`toolchain/nonos-std/sys/process/nonos/program.rs:84`](../toolchain/nonos-std/sys/process/nonos/program.rs#L84 "read")
  takes the same order: a certificate is the signed form; else rooted is
  the tool form, root by
  [`toolchain/nonos-std/sys/process/nonos/program.rs:68`](../toolchain/nonos-std/sys/process/nonos/program.rs#L68 "file_root")
  (`NONOS_FILE_ROOT` as the child sees it, else its working directory),
  caps by [`caps`](../toolchain/nonos-std/sys/pal/nonos/local_spawn.rs#L68 "caps"),
  no `MkLocalSign`; else LocalSign is the local form; else the copy form.
  The choice is pure, in a new `nonos/form.rs`;
  [`toolchain/nonos-std/sys/process/nonos/request.rs:49`](../toolchain/nonos-std/sys/process/nonos/request.rs#L49 "send")
  adds `TOOL_FORM` to the word, after the lengths are measured as the C
  library reads them: E2BIG past 32 bits, ENOEXEC for an empty image.
- **The Go port.** Its start of a child takes the same rooted test, the
  root `cmd.Dir`, and makes no resend; go-test itself takes the start rule
  of the [run](0006-clang-lld-image-bound-plan-side-run.md) page, A2
  ([Go](0006-clang-lld-image-bound-go.md)).
- **What the runners pass. Built.** cc-test makes `<run>/child/<k>` for
  run step k by one exclusive mkdir, with an empty `out/` and a copy of
  each file the step names (`.read FILE`)
  ([`child.c:47`](../userland/nonos_llvm/cc/child.c#L47 "cc_test_child")),
  and adds `posix_spawn_file_actions_addchdir_np` with that absolute path
  before [`posix_spawn`](../userland/nonos_llvm/cc/steps_run.c#L52 "posix_spawn");
  the image stays under `<run>/tool/`, read by its absolute path.
  rustc-test gives each test program `current_dir` at `<run>/child/<k>`,
  made the same way with the fixture copied in
  ([`steps.rs:55`](../userland/nonos_rustc/drive/steps.rs#L55 "run"),
  [`userland/nonos_rustc/drive/run.rs:75`](../userland/nonos_rustc/drive/run.rs#L75 "in_child")).
  cargo, in the process of rustc-test
  ([cargo](0006-clang-lld-image-bound-cargo.md)), builds into `<run>/child/cargo/<name>`, made by one exclusive mkdir ([`make`](../userland/nonos_rustc/drive/cargo_target.rs#L38 "make")),
  and starts a build script at its unit directory `U`,
  `<run>/child/cargo/<name>/[<triple>/]release/build/<pkg>-<hash>`, holding its `OUT_DIR` and a copy of its sources, `U/pkg`,
  with `NONOS_FILE_ROOT` at `U` ([`root`](../userland/nonos_rustc/drive/unit_root.rs#L21 "root")). The
  variable only names the root to ask: the kernel refuses EINVAL one not
  strictly below `<run>/child/` ([route](0006-clang-lld-image-bound-plan-route.md), step 1).
  Every form that roots a child holds step 1 strictly ([`child_root`](../src/security/local_build/child_root.rs#L42 "child_root")), the Go named-image
  form included. Siblings below `<run>/child/` are kept apart by the
  runner, not the kernel. The copy holds each file to the walk ([`opened`](../userland/nonos_rustc/drive/unit_copy.rs#L34 "opened")); the NONOS libc
  ignores `O_NOFOLLOW` on a read open and stats by path, so it rests on
  no other process writing `<run>/tool`.
- **No resend.** A refused request with `TOOL_FORM` is not made again: the
  resend without routes
  ([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL"))
  clears the whole word, the form bit too, and would ask the copy form.
  EINVAL, EPERM and EAGAIN are returned as they come, and EACCES, no
  enrolled local root, is not turned into the ENOEXEC of a signed file
  ([`spawn_form.c:119`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L119 "ENOEXEC")).
  Rust std resends nothing
  ([`form.rs:84`](../toolchain/nonos-std/sys/process/nonos/form.rs#L84 "ask")).
- **Tests that fail on main.** On the
  [side child, built](0006-clang-lld-image-bound-plan-side-child-built.md)
  page, with the reverts each test catches.

## The guest job of the run

GUEST JOB of unit 8 for the
[run](0006-clang-lld-image-bound-plan-side-run.md) page, a development
image with `nonos-capsule-cc-test` and `nonos-capsule-rustc-test` after
units 1 to 8, both steps files as rewritten: the Terminal runs `cc-test` twice and `rustc-test` twice;
expected each run one `SUMMARY` line, crash count 0, the same counts in
both runs of a tool, no `the run directory was not made` line. Then
`cc-test`, stopped by Ctrl-C after its first `RUN` line (SIGINT,
[`userland/capsule_terminal/src/event/interrupt.rs:25`](../userland/capsule_terminal/src/event/interrupt.rs#L25 "SIGINT")), and `cc-test`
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

Where cargo lays the sources and `OUT_DIR` of a unit is closed above: the hook of patch 0010 roots the script at a unit directory of exactly one shape ([`unit_dir`](../userland/nonos_rustc/drive/unit_rule.rs#L48 "unit_dir")).
Conditions 2 and 3 are met only once the review accepts these four pages.
