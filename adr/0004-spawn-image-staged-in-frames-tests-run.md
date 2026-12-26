# ADR 0004: running the booted stage tests

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md): the commands that
build, boot and judge the [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md).

## Build and boot

```
nix develop --command tools/nonos-selftest --only stage
```

Run it from the root of a checkout. It is opt-in: with no `--only` the tool
runs the three boots of the [self-test](../docs/security/self-test-running.md),
as the attack suite judges the stage lane only when named
([`rules.py:48`](../nonos-ci/attack_suite/rules.py#L48 "DEFAULT_BOOTS")).
It runs, in order (`--dry-run` prints them):

```
python3 tools/nonos-dev-image --keys-only
python3 tools/nonos-dev-image --profile selftest --stage
nix run .#qemu -- --image target/dev/tree/target/stage/selftest-dev/nonos.img \
  --fresh --headless --smp 4 --mem 4G --net isolated --serial target/selftest/stage.log
```

- The first brings the copy under `target/dev/tree` up to date with its
  throwaway keys; no key of the checkout is read.
- The second, under `--build-timeout` (7200 s by default), seals the selftest
  profile in the copy with the kernel features `nonos-staged-load`,
  `nonos-capsule-stage-reaper` and `nonos-capsule-spawn-proof`
  ([`tools/nonos_dev_image/features.py:62`](../tools/nonos_dev_image/features.py#L62 "STAGE_FEATURES")),
  beside the `nonos-capsule-attack` of the profile; in the copy alone the
  installer with its own `nonos-staged-load`. The store packs `stage_pad`
  and `stage_page` where the kernel starts the stage reaper
  ([`store.py:41`](../tools/nonos_seal/store.py#L41 "STAGE_FEATURE")),
  `spawn_proof` its own files, and no Linux tool, to fit its 96 MiB
  ([`stage_store.py:25`](../tools/nonos_dev_image/stage_store.py#L25 "STAGE_STORE_OFF")).
  It seals into `target/stage` of the copy, the selftest image left as it was.
- The third, under `--timeout` (3600 s by default), boots it on 4 CPUs
  ([`stage_lane.py:31`](../tools/nonos_selftest/stage_lane.py#L31 "CPUS")),
  4 GiB and an isolated network: `stage_kill` and `stage_parent_death` need
  two CPUs, and the kill points run on each. On a slow guest with no KVM,
  raise `--timeout`.

The boot ends 30 s after `[ATTACK-FAULT]` and the final line of the stage
reaper ([`tools/nonos_selftest/stage_lane.py:55`](../tools/nonos_selftest/stage_lane.py#L55 "REAPER_END")):
`[ATTACK] stage-broker-kill`, or a note that it tried nothing, such as no
installer within 60 s of the other stage tests ending.
As the capsule boot, it ends at once on a kernel panic or a `[FATAL]` line;
and when no `[ATTACK-START]` comes 600 s after the first serial line, or no
attack line, line of spawn_proof or stage line but the idle line for 900 s.
`--no-build` boots the stage image as is, refused when it is missing.

## Why the seal of the copy, not a make lane

The attack capsule, spawn_proof, the stage reaper, `stage_pad` and
`stage_page` are `dev_only`: no make lane signs or enrolls one
([`capsule.mk:205`](../nonos-mk/capsule.mk#L205 "no make lane signs or enrolls")), and the seal does, as for
`userland/capsule_std_tests/run.sh`.
`NONOS_STAGE_TESTS=1` stays the from-source make lane of
`mk/43-store-stage.mk`, and keeps refusing `NONOS_CAPSULE_BINS`
([`43-store-stage.mk:41`](../mk/43-store-stage.mk#L41 "NONOS_CAPSULE_BINS")): no
self-test make lane passes both.

The guard refuses a stage boot whose image is not under `target/dev/tree`,
and a build that is neither make inside the copy nor `tools/nonos-dev-image`
([`guard.py:30`](../tools/nonos_selftest/guard.py#L30 "SEAL")).
`scripts/check_copy_only_features.py` fails any committed build that turns
on the `nonos-staged-load` of the installer.

## The judge

The tool runs it after the boot; by hand:

```
python3 nonos-ci/attack_suite_check.py --log target/selftest/stage.log \
  --boot capsule --boot stage \
  --report target/selftest/report.txt --json target/selftest/report.json
```

The lane is a capsule boot, so its log is judged for the capsule attacks too
([`check.py:28`](../tools/nonos_selftest/check.py#L28 "JUDGED_AS")). On 4 CPUs
the line of another CPU can split the kernel trap dump that
`fault-containment` rests on, or an `[ATTACK]` line: the report then says
`fault-containment: never attempted`, or `a line says ESCAPED or is no
verdict`, and the run fails. When those are its only failures, the boot host
runs `tools/nonos-selftest --only capsule` (one CPU) and sends back both
reports: the capsule attacks are judged by that boot, and the stage attacks
and the `stage lane:` lines by this one. The stage run is still no pass.

## What a pass looks like

The checker prints `attack suite: PASS` and exits 0, as does the tool:

- an `[ATTACK] <name> refused:` line for every capsule attack and for
  `stage-rate`, `stage-kill`, `stage-selfkill`, `stage-parent-kill`,
  `load-flood`, `served-alias-load`, `open-bound` and `stage-broker-kill`,
  each matching its row of `nonos-ci/attack_suite/rows_stage.py`;
- `[STAGE] idle ... entries=0 lost=0` lines, the last with `low=` at least
  4096 ([`stage_lines.py:40`](../nonos-ci/attack_suite/stage_lines.py#L40 "RESERVE"));
- the notes around `stage-tail`, no `[STAGE]` line with `0x`, and no more
  idle lines between them than the seconds the second prints, plus two;
- the notes around the reserve loads, a `[STAGE] promise refused` for each
  of the three parents the begin note names, then the pass line of spawn_proof;
- the note of the broker kill, then `[STAGE] orphan pid=` of that pid, then
  an idle line.

A boot host sends back `target/selftest/stage.log`, `report.txt`, `report.json`,
the `selftest:` lines with their seconds, the exit code and the commit.

## C3, the bench boot

C3 is a boot of its own, judged by its `[BENCH]` lines, not the attack suite:

```
python3 tools/nonos-dev-image --profile dev --offline \
  --with-feature nonos-staged-load --with-feature nonos-bench-micro
nix run .#qemu -- --image target/dev/tree/target/release/dev/nonos.img --fresh \
  --headless --smp 4 --mem 8G --net isolated --serial target/selftest/stage-bench.log --timeout 1800
grep -a '\[BENCH\] stage_masked' target/selftest/stage-bench.log
```

The guest needs 8 GiB or more (64 GiB is the calibrated run of the alloc
page). Each row ends `PASS`, never `FAIL`
([`stage_masked.rs:107`](../src/sys/bench/suite/stage_masked.rs#L107 "pub(super) fn verdict")); under 8 GiB, or on one
CPU, the search and fault rows say `uncalibrated`.
