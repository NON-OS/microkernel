# Host tools: runtime suites and build steps

The host tools whose own tests run in the static checks or the flake, and the
tools a make target calls as one step of a build; part of [Host
tools](host-tools.md). The tools the local gate calls are on [What the gates
run](host-tools-gates.md).

## Runtime comparisons

Each of these holds a run on NONOS against the same runner on Linux. The
booted runs themselves are not part of CI; only the suites of the tools are.

| Tool | What it does | Who runs its suite |
|---|---|---|
| `tools/nonos_go_std` | chooses the Go standard library packages the go-std lane runs on NONOS, says why the others are left out, and plans the batches they are built into, one program each ([`__init__.py:16-18`](../../tools/nonos_go_std/__init__.py#L16-L18 "select.py")) | the flake ([`tools/nix/checks.nix:354`](../../tools/nix/checks.nix#L354 "nonos_go_std")) and the static checks ([`nonos-ci/run-static-checks.sh:6083`](../../nonos-ci/run-static-checks.sh#L6083 "nonos_go_std")) |
| `tools/nonos_go_patches` | holds that the Go patch series applies in order on the files it creates | the flake ([`tools/nix/checks.nix:335-336`](../../tools/nix/checks.nix#L335-L336 "nonos_go_patches")) |
| `tools/nonos_go_compare` | holds `go test std` on NONOS against the same Go on Linux, package by package and test by test ([`__init__.py:16-20`](../../tools/nonos_go_compare/__init__.py#L16-L20 "go test std")) | the flake ([`tools/nix/checks.nix:368`](../../tools/nix/checks.nix#L368 "nonos_go_compare")) and the static checks ([`nonos-ci/run-static-checks.sh:6083`](../../nonos-ci/run-static-checks.sh#L6083 "nonos_go_compare")) |
| `tools/nonos_test262` | pins the test262 tree by one digest and holds NONOS failures of the QuickJS-ng runner against Linux by name ([`__init__.py:16-20`](../../tools/nonos_test262/__init__.py#L16-L20 "test262")) | the flake ([`tools/nix/checks.nix:371`](../../tools/nix/checks.nix#L371 "nonos_test262")) and the static checks ([`nonos-ci/run-static-checks.sh:6083`](../../nonos-ci/run-static-checks.sh#L6083 "nonos_test262")) |
| `tools/nonos_wasm_spec` | holds two runs of the WebAssembly core spec tests together, one line per assertion, by the source line of the assertion ([`__init__.py:16-18`](../../tools/nonos_wasm_spec/__init__.py#L16-L18 "spec-test.log")) | the flake ([`tools/nix/checks.nix:372`](../../tools/nix/checks.nix#L372 "nonos_wasm_spec")) and the static checks ([`nonos-ci/run-static-checks.sh:6083`](../../nonos-ci/run-static-checks.sh#L6083 "nonos_wasm_spec")) |
| `tools/nonos_builtins` | builds the compiler-rt builtins archive linked into C programs and probes its half float routines ([`__init__.py:16-18`](../../tools/nonos_builtins/__init__.py#L16-L18 "compiler-rt")) | the flake ([`tools/nix/checks.nix:359`](../../tools/nix/checks.nix#L359 "nonos_builtins")), which also builds the archive with it ([`tools/nix/capsules.nix:414`](../../tools/nix/capsules.nix#L414 "build.sh")) |

All the flake rows sit in the `static-hygiene` check
([`tools/nix/checks.nix:304`](../../tools/nix/checks.nix#L304 "static-hygiene")).

## Other suites the static checks run

| Tool | What it does | Who runs it |
|---|---|---|
| `tools/nonos_agent_learn` | trains a LoRA adapter offline on the examples of forge runs that merged green; the loss is on the answer alone and the order is shuffled from a fixed seed, so a run repeats ([README](../../tools/nonos_agent_learn/README.md)) | the static checks run its examples suite ([`nonos-ci/run-static-checks.sh:6249`](../../nonos-ci/run-static-checks.sh#L6249 "nonos_agent_learn")) |
| `tools/nonos-linux-keymap` | regenerates `userland/linux_userland/keymap-us.xkb`, the keymap a Wayland guest is given, and prints its new sha256 | nobody: regenerating is a deliberate step. The static checks hold the file to its pin with `scripts/check_keymap.py`, which needs neither tool ([`nonos-ci/run-static-checks.sh:5626-5628`](../../nonos-ci/run-static-checks.sh#L5626-L5628 "check_keymap")) |

## Build steps

| Tool | What it does | Who runs it |
|---|---|---|
| `tools/nonos-fat-fill` | copies a directory tree into a FAT volume in byte order of the names, since `mcopy -s` walks the host directory order and so gave another image hash and other 8.3 short names on another machine | the ISO boot image ([`mk/30-image.mk:31`](../../mk/30-image.mk#L31 "nonos-fat-fill")) and the USB image ([`mk/21-usb-image.mk:24`](../../mk/21-usb-image.mk#L24 "nonos-fat-fill")) |
| `tools/nonos-apple-premmu` | reads the built aarch64 kernel and refuses any instruction an Apple core faults on before its MMU is on: an exclusive or LSE atomic, DC ZVA, an SMC or HVC ([README](../../tools/nonos-apple-premmu/README.md)) | `make nonos-mk-apple-kernel-check` ([`mk/20-build.mk:2092-2093`](../../mk/20-build.mk#L2092-L2093 "nonos_apple_premmu.py")) |
| `tools/nonos-apple-bench` | builds a boot object patched for a guest, boots it on Apple cores under macOS and reads the panel back as text ([the page](../apple/bench.md)) | `make nonos-mk-apple-bench` ([`mk/20-build.mk:2142`](../../mk/20-build.mk#L2142 "tools/nonos-apple-bench")) |
| `tools/nonos-dev-check` | checks an app folder on the host with the same code the Terminal runs before `nonos dev build`, and says what that build will say ([README](../../tools/nonos-dev-check/README.md)) | its own test lane ([`tools/nix/test-lanes.json:20`](../../tools/nix/test-lanes.json#L20 "nonos-dev-check")) |

Each row was read from the tool and the line that calls it on 2026-12-20. None
was run for this page.

## See also

- [Host tools](host-tools.md)
- [What the gates run](host-tools-gates.md)
- [CI](ci.md)
