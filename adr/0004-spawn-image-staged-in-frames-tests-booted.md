# ADR 0004: the booted tests as built for the first release

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review; the
[tests](0004-spawn-image-staged-in-frames-tests.md) page names each test.

The installer alone stages in the first release, one load at a time, so
every staged load of these tests is an `OP_LOAD_BY_NAME` of `stage_pad`
(16 MiB, [`main.rs:38`](../userland/capsule_stage_pad/src/main.rs#L38 "PAD")) or
`stage_page` (one page), which the store of the stage lane alone carries
(`mk/43-store-stage.mk`). Where a row asks for more than that route or a
test capsule can do, the test is adapted, and says so here:

- [`stage_kill.rs:52`](../userland/capsule_spawn_proof/src/stage_kill.rs#L52 "check"): no test capsule holds SpawnBroker, so a
  child group of spawn_proof asks the installer and ends itself mid-stage.
- [`stage_kill.rs:38`](../userland/capsule_attack/src/stage_kill.rs#L38 "stage_kill") and
  [`stage_selfkill.rs:43`](../userland/capsule_attack/src/stage_selfkill.rs#L43 "stage_selfkill"): the kill ends a thread
  in MkCapsuleVerify, not the group, which is the attack capsule itself;
  `stage_selfkill` weighs its own account, with no second application.
- [`stage_reserve.rs:78`](../userland/capsule_spawn_proof/src/stage_reserve.rs#L78 "check"): at the granularity of one run,
  free just under the reserve and one run, all three groups ENOMEM. The
  row asks three stages in flight together, which one at a time cannot be.
  An ENOMEM does not say which bound refused it: the lane asks a
  `[STAGE] promise refused` line of the kernel for each of the three
  parents the begin note names, between the notes around its loads.
- [`reap.rs:61`](../userland/capsule_stage_reaper/src/reap.rs#L61 "pub fn run"): the installer, the one process with
  SpawnBroker, killed once the run of a load it stages is claimed, by the
  stage reaper, the one test capsule with ProcessControl. A load is bounded
  by its parent (`bound.rs`), so the kernel starts it, under
  `nonos-capsule-stage-reaper`, which needs `nonos-staged-load`; only the
  make file of the lane names it and no store carries it
  (`reaper_tests.rs`). It waits for the attack capsule and spawn_proof to
  end, then up to 60 s for the installer, which init starts after it
  ([`wait.rs:56`](../userland/capsule_stage_reaper/src/wait.rs#L56 "pub fn installer"),
  `reaper_wait_tests.rs`). The lane asks `[STAGE] orphan pid=` of the pid its note names, then
  an idle line with `entries=0 lost=0`; the free count only times the kill.
- [`stage_rate.rs:56`](../userland/capsule_attack/src/stage_rate.rs#L56 "stage_rate"): the open class only; the spawn
  and broker classes need senders no test capsule is.
- [`stage_parent_death.rs:57`](../userland/capsule_spawn_proof/src/stage_parent_death.rs#L57 "check"): without the workbench half,
  as spawn_proof is no workbench member.
- [`stage_kill_points.rs:83`](../userland/capsule_spawn_proof/src/stage_kill_points.rs#L83 "check"): MkProcSpawn on the path of
  today, the kernel heap weighed, for the later record that stages it.
- [`stage_parent_kill.rs:60`](../userland/capsule_attack/src/stage_parent_kill.rs#L60 "stage_parent_kill") and
  [`load_flood.rs:75`](../userland/capsule_attack/src/load_flood.rs#L75 "load_flood"): an asker of the installed list
  stands for the shell launch and the commit, which need SpawnWindow;
  `load_flood` floods from 56 threads, not seven child processes.
- [`stage_tail.rs:66`](../userland/capsule_attack/src/stage_tail.rs#L66 "stage_tail"): reads the tail only with
  AttestRead, which the attack capsule does not hold; the lane reads the
  serial log: no `[STAGE]` line with an address, and between the notes
  around the stages no more idle lines than the seconds it prints, two
  allowed for the edges.
- [`served_alias.rs:86`](../userland/capsule_attack/src/served_alias.rs#L86 "loads_verdict") (C1) loads by name beside the
  alias, and [`copy_flood.rs:84`](../userland/capsule_attack/src/copy_flood.rs#L84 "past_bound") is the case past 16 MiB,
  `open-bound`, a row of the stage lane alone.
- [`stage_masked_search.rs:57`](../src/sys/bench/suite/stage_masked_search.rs#L57 "run") (C3):
  each row sized to the guest, held per unit; the zero unit and the free
  time `phys_zero_held` and `phys_free_zeroed_reported`, and the search
  row is its longest single hold. The wait of a page fault is timed once
  the other CPUs run
  ([`stage_fault_wait.rs:91`](../src/sys/bench/suite/stage_fault_wait.rs#L91 "pub(super) fn run")): a
  second CPU takes the lock of the allocator as a fault takes a frame while
  the boot CPU, the one searcher, runs failed searches through `timed.rs`,
  and its longest wait is held to 128 microseconds. The probe line prints
  the fewest holds of a search; under 8, a guest under 8 GiB, no window of
  8 holds was timed and the row is `uncalibrated`, as on the alloc page;
  the 64 GiB guest there is a calibrated run.
- The attack suite judges the stage lane only when it is named,
  `--boot stage`; with no boot named a log is judged as before the lane
  ([`rules.py:48`](../nonos-ci/attack_suite/rules.py#L48 "DEFAULT_BOOTS")).

Not written in the first release: `stage_share.rs`, which needs a launcher
sender and a spawn share that one load at a time never fills, and
`stage_crowd.rs`, which needs 64 child groups where spawn_proof runs two.
Both belong to the later record that moves `MkProcSpawn` into the books.

How to build, boot and judge the lane, and the C3 bench boot, is on the
[run](0004-spawn-image-staged-in-frames-tests-run.md) page.
