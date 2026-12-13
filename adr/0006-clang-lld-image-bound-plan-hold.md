# ADR 0006, plan: the parent a holder admits

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 4a, trust path, with the
[sign](0006-clang-lld-image-bound-plan-sign.md) page.

## Unit 4a: the holder kind recorded and the parent it admits

**What 4a changes.** No cap yet: the mask is unit 4b. `tool_finish.rs`
writes `sign_holder`, `HeldSign::of` the holder or `None`, into
`LocalHold` before the queue. `tool_parent::holds` gains its last clause:
the parent was installed with the Terminal holder. spawn_proof, the
install role and a copy (it passes no holder) are each EPERM.

**What the clause assumes.** It admits by spawn site, not by a person
present. init starts the boot Terminal as it starts spawn_proof
([`apps_work.rs:57`](../src/userspace/init/spawn_plan/apps_work.rs#L57 "spawn_terminal_capsule")),
and recovery opens one
([`wizard_plan.rs:47`](../src/userspace/init/spawn_plan/wizard_plan.rs#L47 "request_instance")).
The assumption is that only a person drives the input of a Terminal. Two
Terminal builds break it: `nonos-autorun-selftest` and
`agentproof-headless`
([`Cargo.toml:28`](../userland/capsule_terminal/Cargo.toml#L28 "nonos-autorun-selftest"),
[`Cargo.toml:33`](../userland/capsule_terminal/Cargo.toml#L33 "agentproof-headless"))
run a scripted line
([`probe.rs:28`](../userland/capsule_terminal/src/term/terminal/selftest/probe.rs#L28 "on_enter"),
[`boot.rs:59`](../userland/capsule_terminal/src/term/terminal/agentproof/boot.rs#L59 "on_enter")).
A new `check_tool_terminal.py` under `scripts/`, run by the static checks, fails
when a build pairs either with `nonos-capsule-cc-test` or
`nonos-capsule-rustc-test`: a make target that sets
`terminal_CARGO_FEATURES` to a scripted feature and builds a kernel
profile with a tool feature (today
[`20-build.mk:1701`](../mk/20-build.mk#L1701 "nonos-autorun-selftest")
builds `microkernel-terminal-smoketest`, which has none), and an image
whose terminal entry in `capsules.json` names one, as
[`image.py:67`](../tools/agentproof_gauntlet/image.py#L67 "agentproof-headless")
writes in a copy; for that copy an assert beside
[`config.nix:353`](../tools/nix/config.nix#L353 "nonos-capsule-go-tests")
refuses the pair. Its self-test plants each pair.

- Files: `sign_holder.rs` (new) and `mod.rs` under `src/userspace/`,
  `holder_kind.rs` (new) and `mod.rs` under `src/security/local_build/`,
  `runner/start.rs`, `tool_finish.rs`, `pcb_hold.rs`, `tool_mark.rs`,
  `check_tool_terminal.py` (new, under `scripts/`), `run-static-checks.sh`,
  `tools/nix/config.nix`,
  `tool_parent.rs`, `role_spawn.rs`, `capsule_linux/install.rs`,
  `capsule_linux/terminal/run.rs`, `capsule_terminal/spawn.rs` (125
  lines: its window table moves to a new `instances.rs`),
  `capsule_spawn/instance/` (`mod.rs` keeps only `mod` and `pub use`:
  `InstanceSpawn`, `spawn_next` and `spawn_next_held` move to a new
  `spawn.rs`), `capsule_spawn/mod.rs`, `capsule_spawn_proof/spawn.rs`,
  the proofs.
- Tests that fail on main, in `userland/kernel_proofs/src/process/local_build/`:
  - `holder_tests.rs`, glue: `linux_install` called once, in
    `spawn_install_role`; `terminal` twice, at the two Terminal spawns;
    `spawn_proof` once; no constructor called anywhere else under `src/`;
    the shared `spawn`, the terminal run and `spawn_next` pass `None`;
    the struct derives neither `Clone`, `Copy` nor `Default` and its field
    is private; `LocalSignHolder` appears in no `CapsuleSpecVerified`,
    `InstanceSpawn`, manifest or `static`; a variant of `HolderKind` is
    built only in `LocalSignHolder::kind`, read elsewhere only in
    `tool_parent.rs` (and `sign_mask.rs` from unit 4b); `sign_holder` is
    written only in `tool_finish.rs`, from `params.start`, and `inherit`
    names it nowhere (`start_glue_tests.rs`, unit 1); `HeldSign::of`
    takes `&LocalSignHolder`; `HeldSign` derives neither `Clone` nor
    `Copy`; the `MaskIn` part is in `mask_tests.rs` (unit 4b);
  - `tool_parent_tests.rs` gains: a parent with both bits and the kind
    `None`, `LinuxInstall` or `SpawnProof` is EPERM; `Terminal` with both
    is admitted.
- Reverts caught: a fifth call site of a constructor; a fourth
  constructor; the holder made in the shared `spawn`, so RUN gets it; a
  Terminal spawn left without it (`MkToolRun` from that Terminal then
  EPERM); `holds` without the kind clause, so spawn_proof starts a tool;
  `spawn_next` passing a holder; `HeldSign::of` taking a `HolderKind`; a
  `HolderKind::Terminal` built in `copy.rs`; a second writer of
  `sign_holder`; `inherit` copying `sign_holder` to a thread; `HeldSign`
  deriving `Clone`; a scripted Terminal paired with a tool feature in a
  make target or an image.
- Review: whether a module under `src/userspace` other than the three
  can reach a constructor unseen by the glue test (a macro, a re-export);
  whether `pub(crate)` plus the glue test would serve as well; whether
  any other build drives a Terminal line with no person.
