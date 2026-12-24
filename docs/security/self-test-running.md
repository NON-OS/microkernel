# The self-test: running it, and the three boots

This page covers how to run the self-test, the three boots it makes and the panic boot of the Linux box.

## Running it

```
make selftest                                  # all three boots, then the verdict
make selftest SELFTEST_ARGS=--dry-run          # the commands, run nothing
nix develop --command tools/nonos-selftest --only capsule --iommu
```

| option | what it does |
|---|---|
| `--only NAME` | one boot, `capsule`, `attest` or `linux`; repeat for more. The checker then judges those boots' attacks alone, and the report `boots` line names them. `stage`, the stage lane of ADR 0004, runs only when named ([its commands](../../adr/0004-spawn-image-staged-in-frames-tests-run.md)) |
| `--iommu` | the capsule boot behind an emulated Intel IOMMU, through `nix run .#qemu` `--lane iommu=intel` |
| `--no-build` | use the copy under `target/dev/tree`, its throwaway keys and its sealed image as they are; refused when any of them is missing |
| `--timeout S` | seconds each boot may take (default 3600); the build of the linux boot is not in it |
| `--build-timeout S` | seconds each build may take: the selftest image build and seal, the image of the linux lane, and each part of the attest image (default 7200) |
| `--out DIR` | where the logs and the report go (default `target/selftest`) |

Each boot runs in a process group of its own and is stopped as a whole: once the lines
it waits for are in its log and a settle time has passed, or at `--timeout`
(`tools/nonos_selftest/watch.py`). A boot that is stopped at the bound has not finished,
and the run fails.

Exit codes: 0 when every boot ran and every attack was refused. 1 when an attack escaped
or never ran, or when a boot did not finish. 2 when a build failed, a tool could not
start, or a log could not be read. 3 when nothing failed but a build reached
`--build-timeout`: that lane is reported `not run`, never passed and never failed, and
the checker does not judge it.

No boot reads or makes a key in this checkout. First, `tools/nonos-dev-image` brings
its copy of the tree under `target/dev/tree` up to date and makes throwaway keys there
and only there: every key the catalogue names, the attack capsule publisher among
them. With the capsule boot planned it also seals the `selftest-dev` image; without it,
`--keys-only` makes the copy and its keys alone. Then:

- **capsule** boots that image with `nix run .#qemu`, on one CPU. The kernel trap dump
  is several writes, and on more than one CPU the line of another CPU can land inside it.
- **attest** is make `nonos-mk-attest-refusal-run`, run inside the copy with the copy
  signing key, so it signs with the copy throwaway trust anchor and `proof_io` keys. Its
  image is built in three parts, each under `--build-timeout`: the refusal variants with
  their STARK enrollment, the kernel, then the loader and the ESP. It packs and boots an
  ESP of its own, `target/attest-refusal/esp`, so the linux build never repacks it.
- **linux** is make `nonos-mk-run-serial-log` with `NONOS_DEV=1 NONOS_LINUX_GUESTS=1
  LINUX_GUEST_SET=suite`, inside the copy. `userland/linux_guests/Guests.mk` mints its
  scratch guest publishers under the `.keys/` of the copy. Its image is built first, under
  `--build-timeout`: the kernel, the ESP and the store, with every guest built and the
  capsules and guests enrolled (`tools/nonos_selftest/linux_lane.py`). Only then does the
  boot start, under `--timeout`, and make finds that image current. With `--no-build`
  the image is used as it is.

Each step prints its seconds, as `selftest: linux build: exited 0 after N s`, and a part
as `selftest: attest build 2 of 3: exited 0 after N s`.

Every make boot runs with `QEMU_IOMMU=intel`: the machine of the IOMMU lane, with
interrupt remapping and every virtio device behind the unit (`mk/10-qemu.mk`). A test
image confines device DMA, so its kernel stops at once on a machine without one. The
stage boot takes `--lane iommu=intel`. Only the capsule boot runs on both machines, behind
the unit with `--iommu`; `tools/nonos_selftest/test_lane_iommu.py` holds every other lane
to one.

Before anything runs, `tools/nonos_selftest/guard.py` refuses a plan with a make boot
outside the copy, a signing key or a booted image outside it, or a build that is neither
make in the copy nor `tools/nonos-dev-image` (exit 2). No row needs the release seal.

The run passes only when the checker passed and every boot of the plan ran to its end; a
run in which no boot ran passes nothing (`verdict`, `tools/nonos_selftest/run.py`). Every
checker of the self-test, a function named `verdict`, `judge`, `summary`, `control` or
`case` in `tools/nonos_selftest`, `nonos-ci/attack_suite` or `tools/nonos_kernel_replay`,
is fed one run it must pass and an empty, a failed and a dead run it must pass none of; a
checker that is not fed them fails the static checks (`tools/nonos_bad_runs/checkers.py`).
Each function named `refusal`, `failed` or `fatal` there, which says why a boot or a plan
is refused, is fed a clean run it must not refuse and runs carrying its line, each of
which it must refuse; an empty or a dead run is failed by the checkers, not by these.

## The three boots

| boot | attacker | attacks | ends when |
|---|---|---|---|
| capsule | `userland/capsule_attack`, the last capsule init spawns | `cap-escape`, `foreign-memory`, `service-squat`, `held-escape`, `deputy-escape`, `market-escape`, `settle-escape`, `reply-twice`, `fault-containment` | its `[ATTACK-FAULT]` line is in the log, plus 30 s |
| attest | the spawn gate of the probe kernel, against four tampered trailers (`src/userspace/attest_refusal`) | `trailer-flip`, `trailer-extra-cap`, `trailer-kernel-kind`, `trailer-stale-epoch` | make lane ends; it stops QEMU at 240 s |
| linux | `/bin/suite` under the Linux personality (`userland/linux_guests`) | `linux-fs-escape`, `linux-foreign-memory`, `linux-raw-syscall` | all three attacks are in the log, plus 10 s; or at once on a panic, on no attack line 1200 s after the first serial line, or on nothing new 300 s after the last |

### A panic inside a box

The selftest image `capsule_linux` is built with the `selftest-panic` feature, and no other
image is. In that image, `linux --box strict --selftest-panic` makes the personality panic on
purpose, right after the box is armed and before any program runs. The Terminal then has no
report, and the run ends with 134. On screen it says `linux: the box sent no report:
capsule_linux stopped on an internal error (exit 134), so what the program tried is not known`.
On serial it writes `[BOX-MISSING] v=1 report=none capsule_failed=yes exit=134 source=terminal`.
This is typed in the selftest image Terminal: no attacker in the three boots above types it.

`tools/nonos-dev-image --profile selftest` turns the feature on, in its own copy of the tree
only. `scripts/check_copy_only_features.py`, in the static checks and the flake `static-abi`
check, fails any committed build that names it: `tools/nix/capsules.json`, a `Capsule.mk`, or
`capsule_linux` default features. It also fails if the tool turns it on outside that profile.
Its `--self-test` makes each of those four mistakes and must catch every one.
