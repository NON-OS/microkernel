# ADR 0006, plan: unit 7, the probe as built

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006: what
is built of the [probe](0006-clang-lld-image-bound-plan-side-probe.md)
page, host tested; no booted run, no build of LLVM.

## What is built

- The probe: [`probe.c:28`](../userland/nonos_musl/overlay/dev/probe.c#L28 "nonos_dev_probe_tool_form")
  fills its request field by field, as an initializer was folded into a
  constant read from data; made by
  [`dev_probe.sh:22`](../userland/nonos_musl/dev_probe.sh#L22 "in_libc"),
  linked by [`CMakeLists.txt:43`](../userland/nonos_llvm/cc/CMakeLists.txt#L43 "NONOS_DEV_PROBE"),
  called by [`mark.c:23`](../userland/nonos_llvm/cc/mark.c#L23 "cc_test_mark").
- `--dev`: [`dev.sh:32`](../tools/nonos_native_check/dev.sh#L32 "dev_probe"),
  on [`build.sh:85`](../userland/nonos_llvm/build.sh#L85 "--dev"), its one
  call held by `dev_probe_calls.py`. The last
  function of the library was read as one of the program
  ([`traps.awk:69`](../tools/nonos_native_check/traps.awk#L69 "owner = side")).
- The runs: [`tool_runs.rs:70`](../src/userspace/init/tool_runs.rs#L70 "ended("),
  run by the kernel, when cc-test is embedded, through [`tool_selftest.rs:55`](../src/userspace/init/tool_selftest.rs#L55 "run_all").
- Tests: `refuses` (`refuses_dev.sh`), `test_dev_probe.py`,
  `test_dev_probe_calls.py`, `test_dev_probe_build.py`,
  `test_dev_probe_refuses.py`, `test_runner_mark.py`, `tool_mark.rs`,
  `tool_runs.rs` (every run on a stand-in host), and
  `probe_tests` of the fake kernel of the C library, which runs both probe
  calls and reads every argument. Planted and caught: a relocation accepted,
  in any section or outside the code alone (`.init_array`), a section past
  the list, `--dev` on a program not named cc-test, a local symbol skipped, at the build or by `--dev`, the `llvm-nm` test,
  the trap scan, the machine, the section or the section flag check
  dropped, a written code section taken; a third word
  other than `--dev` taken as it; the probe built without
  `-fno-stack-protector`, `-ffunction-sections` or `-ffreestanding`; a
  second `--dev` call in each shell form, `${D:---dev}`, quoted pieces and
  backslashes among them, a word after NONOS_MUSL the shell makes at run
  time, after a quoted or split mode word, a check in any variable or a
  continued line, CHECK set
  in another form, or the one moved off the cc-test line or onto a line that
  only names cc-test, or the exact line moved to another file, a `#` line
  of C read as a comment, a new untracked
  file left unread; the probe or its directory in a release list, or in the
  sysroot; the probe in `libc.a`; each argument of the probe changed
  (`reverts_probe.py`); the fixed yields; a mark run dropped or in an
  image without cc-test; a wait on another pid; a refused start or a run
  that never ends left untold. Not run: LLVM, so not cc-test
  itself, and aarch64 `refuses` (no builtins here).

## Open

- The step `selftest.mark` of the guest job, which reads the boot log of
  the two runs.
- cc-test built and held with `--dev` (the build of LLVM was not run), and
  the stripped size of cc-test with the probe in it.
