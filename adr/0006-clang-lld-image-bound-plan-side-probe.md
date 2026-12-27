# ADR 0006, plan: unit 7, the probe of `cc-test mark`

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Built
and host tested, no booted run
([built](0006-clang-lld-image-bound-plan-side-probe-built.md)), but for
the step `selftest.mark`: the library entry the
[side](0006-clang-lld-image-bound-plan-side.md) page waits for, and the
two runs of the self-test entry. The run is on the
[run](0006-clang-lld-image-bound-plan-side-run.md) page, the review list on
the [child](0006-clang-lld-image-bound-plan-side-child.md) page.

## The probe. TRUST PATH

cc-test is held native
([`build.sh:89`](../userland/nonos_llvm/build.sh#L89 "cc-test is not native")),
the library shows no NONOS call to a program
([`nonos.h:8`](../userland/nonos_musl/overlay/src/nonos/nonos.h#L8 "Nothing here is visible")),
`posix_spawn` makes no request without ProcessSpawn
([`spawn.c:267`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L267 "MK_CAP_CHECK")),
and the library makes no `MkLocalSign` at all. The trap is inline
([`userland/nonos_musl/overlay/src/nonos/nonos.h:58`](../userland/nonos_musl/overlay/src/nonos/nonos.h#L58 "static inline")),
so a function that uses it traps itself, and the check takes such a
function only when it is, instruction for instruction, the function of
that name in `libc.a` or the start files
([`nonos-native-check:105`](../tools/nonos-native-check#L105 "libc.a"),
[`traps.awk:55`](../tools/nonos_native_check/traps.awk#L55 "own")).

Taken: a dev object of the C library build, and one named widening of the
check.

- `probe.c` and `nonos_dev_probe.h`, new files in the `dev` overlay of
  nonos_musl:
  `nonos_dev_probe_tool_form` and `nonos_dev_probe_local_sign`, each one
  `__nonos_trap` with fixed arguments, its answer returned. The arguments
  are built on the stack from immediates, never read from data. The build
  of the library makes the object at the fixed path
  `$NONOS_MUSL/dev/nonos_dev_probe.o` with the flags of `libc.a` and
  `-fno-stack-protector -ffunction-sections -ffreestanding` (no unwind
  table), outside the sysroot and never in `libc.a`, and fails when
  `libc.a` defines either name or the object any other symbol. The `CMakeLists.txt` of cc-test links it; nothing else
  does.
- `nonos-native-check program ARCH FILE NONOS_MUSL --dev` disassembles
  that object with the library, after `llvm-nm` shows it defines exactly
  the two names: every defined symbol counts, a local `t` included. It
  refuses unless FILE is a `bin/cc-test`, `llvm-readelf -r` shows no
  relocation in any section, since a relocated instruction becomes a
  wildcard
  ([`traps.awk:86`](../tools/nonos_native_check/traps.awk#L86 "R_")) and one
  in `.init_array` runs a probe at every start, no section is there past
  the code, symbol and note ones, the code ones `AX` and the rest neither
  written nor run, and the trap scan of the object reports
  exactly the two names. So FILE may
  trap in those two functions more, each held instruction for instruction
  to the object. A repository test finds exactly one `--dev` call, on the
  cc-test line of `build.sh`
  ([`build.sh:89`](../userland/nonos_llvm/build.sh#L89 "cc-test is not native")).
  clang and lld are checked as before, and `refuses` runs once more with
  `--dev`, every function of `traps.c` still refused.

Not taken: a raw trap in cc-test, an `own` verdict
([`nonos-native-check:115`](../tools/nonos-native-check#L115 "traps into the kernel itself"));
the two functions in `libc.a`, where every program built on the machine
could link them; `__nonos_syscall`, which answers ENOSYS to every number
that is not Linux
([`userland/nonos_musl/overlay/src/nonos/sys.c:743`](../userland/nonos_musl/overlay/src/nonos/sys.c#L743 "ENOSYS"));
`--traps`, which holds names, not instructions.

No new capability: the kernel is the boundary, not the native rule. Any
process can trap, and the kernel answers by the declared word
([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared"))
and the start rule. `MkLocalSign` is made today by Rust std
([`local_spawn.rs:77`](../toolchain/nonos-std/sys/pal/nonos/local_spawn.rs#L77 "tag")),
the tool form by any trap, refused to every caller until unit 8
([`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L83 "refused"), now the release answer).
The probe holds no bit; its arguments start and mint nothing: a four-byte
image that is no ELF and the root `/`; 64 zero bytes, caps 0 and no
output buffer, so `MkLocalSign` writes no tag. cc-test is dev-only.
These are facts of the code of the probe, not of what reaches the kernel:
the request and the 64 bytes sit below the stack pointer and go by
pointer, so another thread of cc-test can rewrite them before the trap.
Only the kernel, refusing both calls to a tool without the bits, holds it.

**Two runs.** A tool the kernel starts holds neither bit (row A9): its first
such call ends it, SIGSYS, status 159. Under `nonos-capsule-cc-test`,
[`MARKS`](../src/userspace/init/tool_runs.rs#L45 "MARKS") adds
`cc-test mark form` and `cc-test mark sign`, each `StartedBy::Kernel`.
Fixed yields
([`tool_wait.rs:18`](../src/userspace/init/tool_wait.rs#L18 "Fixed yields prove nothing"))
do not prove a run ended, and a start while it lives is EEXIST; so after
each run the loop yields until
[`sys_pid_alive`](../src/syscall/microkernel/process/alive.rs#L20 "sys_pid_alive")
of its pid is not 1, at most 64000 times, else prints `TOOL-SELFTEST run
did not end`. The name goes at the zombie
([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md)). `mark` comes
before the create of the run. Each run prints `MARK form` or `MARK sign`, makes
its call, then `MARK answer` and the value. The step `selftest.mark`
reads, per run, the name, one `[CAP-DENY] pid=` line, one `[CAP-KILL]`
line, no answer line and no `did not end`. A Caller start keeps both bits
and prints an answer: EPERM before unit 8, from `refused` or
[`local_sign.rs:28`](../src/syscall/microkernel/local_sign.rs#L28 "refused");
from unit 8 the tool form with root `/` is EINVAL ([`child_root`](../src/security/local_build/child_root.rs#L42 "child_root")). Either
answer line catches that revert.

## Tests and reverts

- `tools/nonos-native-check refuses` with `--dev`: each function of
  `traps.c` refused; a copy of the probe built with another argument
  refused as `own`; a probe that reads its arguments from rodata refused;
  a static trapping helper in the object refused; cc-test checked without
  `--dev` refused.
- The repository test: one `--dev` call in the tree, on the cc-test line.
- The build of the library: a probe name planted in `libc.a`, and a third
  global in the object, each fail it.
- The fake kernel of the C library runs both probe calls and reads each
  argument: the tool form bit, the image, the root, caps 0 and no output
  buffer.
- `spawn_bound_proofs`: `TESTS` holds both mark runs as
  `StartedBy::Kernel`, and the loop waits on the pid of each run.
- Reverts caught: `--dev` read for clang; the `llvm-nm` test dropped; the
  probe archived into `libc.a`; the fixed yields back in place of the wait;
  each argument of the probe changed.
