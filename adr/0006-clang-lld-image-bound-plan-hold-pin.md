# ADR 0006, plan: the source pin of the holder

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
4a, trust path, with the [sign](0006-clang-lld-image-bound-plan-sign.md)
and [hold](0006-clang-lld-image-bound-plan-hold.md) pages: the guard the
type cannot give, then the files, tests and reverts of the unit. Built is
not booted: every answer below is a host test or a prediction.

## What the type holds and what the pin holds

The type holds against safe code: a private field, constructors visible
under `crate::userspace` alone, no `Clone`, `Copy` or `Default`, and a
record whose `sign_holder` field and `HeldSign` type are private to
`pcb_hold.rs`, written by `record_holder(&LocalSignHolder)` and read by
`holder_kind`. Unsafe code is not held by it: a transmute of a byte, or a
pointer read cast to the type, makes a token with no constructor, and the
kernel has other `unsafe`. The source pin is the guard against that, and
against a safe path the compiler admits under `crate::userspace` (a macro,
an alias, an `impl` of a trait). It is a scan of the source, not the
compiler.

`holder_pin.rs` in the proof crate holds every source under `src/`:

- only the ten files of `ALLOWED` (`holder_sites.rs`) may name
  `LocalSignHolder`, in a comment or not, and each must (`install_caps.rs`
  joins with unit 4b);
- none of those ten may hold `unsafe`, `transmute`, `cast::<`, `.cast(`,
  `as *const`, `as *mut`, `ptr::` or `macro_rules!`, or invoke a macro
  but `cfg`, `env`, `format`, `matches` and `vec`;
- each of the ten names `linux_install`, `terminal` and `spawn_proof`,
  bounded by no other name, a fixed number of times outside a comment
  line: as a call, a path, a macro argument, a word split over lines or a
  word in a string alike;
- every line of `src/` that hands a holder on is one of the 30 of
  `SITES` (three of them the `MaskIn` lines of unit 4b, `copy.rs` with
  its `holder: None,`): a `spawn_role` or `spawn_next_held` line, a
  `Start` literal naming `holder`, `holder: Some(`, a field `holder` on a line of its
  own, `.holder`, `record_holder`, `.sign_holder` and `HeldSign`.

`holder_tests.rs` holds `sign_holder.rs` to its four functions, by head
line, three struct literals `{ kind: HolderKind::` and no `Self::`, so a
free function returning the type there is a fourth constructor.
`holder_call_tests.rs` refuses a `type` item at any visibility, a `use`
rename or an `impl` naming `LocalSignHolder` or `HeldSign`, and a glob
import of `sign_holder` or `pcb_hold`.

`holder_pin_tests.rs` plants each forgery of `holder_plants.rs` in a copy
of the sources and asks that the pin refuse it: a macro making the token
in a new file, a `pub(crate) type` with an `impl Default`, a macro in an
allowed file, a macro of another file invoked in one, a transmute, a
pointer cast, a call split over lines, a holder forged in a `Start`, set
after it, or put on a line of its own, a third holder given to
`spawn_role`, a held kind moved between records, and `HeldSign` named
outside its file.

- Files: `sign_holder.rs` (new) and `mod.rs` under `src/userspace/`,
  `holder_kind.rs` (new) and `mod.rs` under `src/security/local_build/`,
  `runner/start.rs`, `runner/verified.rs`, `tool_finish.rs`,
  `install.rs`, `pcb_hold.rs`, `tool_mark.rs` and the `mod.rs` of
  `process` and `process/core`, `check_tool_terminal.py`,
  `tool_terminal_lines.py` and `tool_terminal_fixture.py` (new, under
  `scripts/`), `run-static-checks.sh`, `tools/nix/config.nix`,
  `tool_parent.rs`, `role_spawn.rs`, `capsule_linux/install.rs`,
  `capsule_linux/terminal/run.rs`, `capsule_terminal/spawn.rs` (125
  lines on main, 106 after: its window table moves to a new `instances.rs`),
  `capsule_spawn/instance/` (`mod.rs` keeps only `mod` and `pub use`:
  `InstanceSpawn`, `spawn_next` and `spawn_next_held` move to a new
  `spawn.rs`), `capsule_spawn/mod.rs`, `capsule_spawn_proof/spawn.rs`,
  `tool_capsules/spec.rs`, the proofs.
- Tests that fail on main, in `userland/kernel_proofs/src/process/local_build/`:
  - `holder_tests.rs` and `holder_record_tests.rs`, glue: `linux_install`
    called once, in `spawn_install_role`; `terminal` twice, at the two
    Terminal spawns; `spawn_proof` once; no constructor called anywhere
    else under `src/`, a call found by the scan of `holder_call_tests.rs`
    by the name of the constructor; the shared `spawn`, the terminal run
    and `spawn_next` pass `None`; the struct derives neither `Clone`,
    `Copy` nor `Default` and its field is private; `LocalSignHolder`
    appears in no `CapsuleSpecVerified`, `InstanceSpawn`, manifest,
    `static` or `LocalHold`; a variant of `HolderKind` is built only in
    `sign_holder.rs` and read only by `starts_tools`, whose one caller is
    `tool_parent.rs` (`sign_mask.rs`, unit 4b, asks only whether a kind
    is given); `record_holder`
    is called only in `tool_finish.rs`, from `params.start`, `inherit`
    names `sign_holder` nowhere (`start_glue_tests.rs`, unit 1), and
    `HeldSign` is named nowhere but `pcb_hold.rs`; the `MaskIn` part is
    in `mask_glue_tests.rs` (unit 4b);
  - `holder_pin_tests.rs`: the pin above, and each forgery refused;
  - `tool_parent_tests.rs` gains: a parent with both bits and the kind
    `None`, `LinuxInstall` or `SpawnProof` is EPERM; `Terminal` with both
    is admitted;
  - `start_glue_tool_tests.rs` gains: the record of a start fails closed
    for a pid gone, `SpawnError::Killed` before any write, and install
    asks it with `?`;
  - `userland/kernel_proofs/src/userspace/holder_thread_tests.rs`: a
    token of each kind made under `crate::userspace` is kept by the
    record of its process, and a thread of it holds none.
- Reverts caught, in the code: a fifth call site of a constructor; a
  fourth constructor; a free function returning the token in
  `sign_holder.rs`; the holder made in the shared `spawn`, so RUN gets
  it; a Terminal spawn left without it (`MkToolRun` from that Terminal
  then EPERM); `holds` without the kind clause, so spawn_proof starts a
  tool; `starts_tools` admitting any holder; `spawn_next` passing a
  holder; `record_holder` taking a `HolderKind`; a `HolderKind::Terminal`
  built in `copy.rs`; a second writer of `sign_holder`; `inherit` copying
  `sign_holder` to a thread; `HeldSign` or `LocalSignHolder` deriving
  `Clone`; the record returning quietly for a pid gone; install ignoring
  the record; the token kept in a spec; a Terminal holder made in
  `tool_capsules/spec.rs` through a `use` alias, a type alias, a function
  pointer or an `impl` of the type there; a glob import of `sign_holder`;
  each forgery of `holder_plants.rs`, planted in the tree.
  In the check: a scripted Terminal paired with a tool feature in a make
  target or an image; a handed line naming a tool of a tool tree by each
  route.
- Review: whether the pin misses a path to a token that names neither
  the type nor a site of `SITES`; whether any other build drives a
  Terminal line with no person.
