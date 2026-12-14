# ADR 0006, plan: unit 7, the probe as built

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006: what
is built of the [probe](0006-clang-lld-image-bound-plan-side-probe.md)
page, host tested; no booted run, no build of LLVM.

## What is built

- The probe: [`probe.c:28`](../userland/nonos_musl/overlay/dev/probe.c#L28 "nonos_dev_probe_tool_form")
  fills its request field by field, as an initializer was folded into a
  constant read from data; made by
  [`dev_probe.sh:21`](../userland/nonos_musl/dev_probe.sh#L21 "in_libc"),
  linked by [`CMakeLists.txt:43`](../userland/nonos_llvm/cc/CMakeLists.txt#L43 "NONOS_DEV_PROBE"),
  called by [`mark.c:23`](../userland/nonos_llvm/cc/mark.c#L23 "cc_test_mark").
- `--dev`: [`dev.sh:20`](../tools/nonos_native_check/dev.sh#L20 "dev_probe"),
  on [`build.sh:85`](../userland/nonos_llvm/build.sh#L85 "--dev"). The last
  function of the library was read as one of the program
  ([`traps.awk:69`](../tools/nonos_native_check/traps.awk#L69 "owner = side")).
- The runs: [`tool_selftest.rs:55`](../src/userspace/init/tool_selftest.rs#L55 "tool_wait::ended").
- Tests: `refuses` (`refuses_dev.sh`), `test_dev_probe.py`,
  `test_dev_probe_build.py`, `test_runner_mark.py`, `tool_mark.rs`.
  Planted and caught: a relocation accepted, a local symbol skipped, the
  `llvm-nm` test dropped, a second `--dev` call, the probe in a release
  list, the probe in `libc.a`, the fixed yields. Not run: LLVM, so not
  cc-test itself, and aarch64 `refuses` (no builtins here).

## Open

- The step `selftest.mark` of the guest job, which reads the boot log of
  the two runs.
- cc-test built and held with `--dev` (the build of LLVM was not run), and
  the stripped size of cc-test with the probe in it.
