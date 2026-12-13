# ADR 0006, plan: the holder token of LocalSign

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 4a, trust path.

## Unit 4a: `LocalSignHolder` (T4) and the parent it admits

LocalSign reaches a process today by its spec: the install role of the
Linux personality
([`roles.rs:47`](../src/userspace/capsule_linux/roles.rs#L47 "LocalSign")),
the Terminal on a development kernel
([`spawn.rs:60`](../src/userspace/capsule_terminal/spawn.rs#L60 "dev_build_caps")),
and spawn_proof
([`spawn.rs:60`](../src/userspace/capsule_spawn_proof/spawn.rs#L60 "LocalSign")).
The role is a `const`
([`roles.rs:35`](../src/userspace/capsule_linux/roles.rs#L35 "INSTALL")),
its spec a local built per call
([`role_spawn.rs:39`](../src/userspace/capsule_linux/role_spawn.rs#L39 "CapsuleSpecVerified")),
so neither its address nor its name is an identity.

**The type.** A new `sign_holder.rs` under `src/userspace/` holds
`pub(crate) struct LocalSignHolder { kind: HolderKind }`, its field
private, deriving neither `Clone`, `Copy` nor `Default`, with three
constructors, `linux_install`, `terminal` and `spawn_proof`, each
`pub(in crate::userspace)`, and `pub(crate) fn kind(&self)`. `HolderKind`
is a plain enum of the three in a new pure `holder_kind.rs` under
`src/security/local_build/`, so a proof crate mounts it
without the token.

**What compiles and what it guarantees.** A path in `pub(in path)` must
name an ancestor of the module of the item. `crate::userspace` is the
parent of `crate::userspace::sign_holder` and holds the three callers,
`capsule_linux::install`, `capsule_terminal::spawn` and
`capsule_spawn_proof::spawn`, so the constructors compile there and are
private everywhere else (E0624); a struct literal outside the module
fails on the private field (E0451). By type, then: no code outside
`src/userspace` makes a holder, not a syscall handler, not the loader,
not the runner of `kernel_core`. The type does not say which module under
`src/userspace` makes one: `tool_capsules` and `init` share that subtree.
The glue test of the hold page pins each constructor to its call sites;
that is a test, not a rule of the type, and is put to the review.

**How it travels.** By value, as an argument, then inside the `Start`
of unit 3; never in a spec, a `static`, a manifest or a process record:

- the install role: `spawn_role`
  ([`role_spawn.rs:36`](../src/userspace/capsule_linux/role_spawn.rs#L36 "spawn_role"))
  takes `Option<LocalSignHolder>` as a third argument and moves it into
  the `Start`. A new `spawn_install_role` in `capsule_linux/install.rs` is
  the one caller of `linux_install`, used by `spawn_install` and
  `spawn_uninstall`
  ([`install.rs:34`](../src/userspace/capsule_linux/install.rs#L34 "spawn_install"),
  [`install.rs:50`](../src/userspace/capsule_linux/install.rs#L50 "spawn_uninstall")).
  The shared `spawn`
  ([`install.rs:65`](../src/userspace/capsule_linux/install.rs#L65 "fn spawn"))
  serves RUN and TERMINAL too and passes `None`, as does the terminal run
  ([`run.rs:44`](../src/userspace/capsule_linux/terminal/run.rs#L44 "spawn_role"));
- the Terminal, at the boot spawn
  ([`spawn.rs:106`](../src/userspace/capsule_terminal/spawn.rs#L106 "spawn_terminal_capsule"))
  and each window
  ([`spawn.rs:93`](../src/userspace/capsule_terminal/spawn.rs#L93 "spawn_terminal_instance")).
  [`InstanceSpawn`](../src/kernel_core/process_spawn/capsule_spawn/instance/mod.rs#L41 "InstanceSpawn")
  gains no field: a new `spawn_next_held(app, holder)` takes it beside the
  app, and
  [`spawn_next`](../src/kernel_core/process_spawn/capsule_spawn/instance/mod.rs#L67 "spawn_next")
  calls it with `None`, so the 12 files other than the Terminal that
  build an `InstanceSpawn` do not change and pass none;
- `spawn_spawn_proof_capsule`
  ([`spawn.rs:37`](../src/userspace/capsule_spawn_proof/spawn.rs#L37 "spawn_spawn_proof_capsule")).

Three constructors, four call sites (amendment A2). `spawn_verified_start`
owns the `Start`; `InstallParams` borrows it, by reference, for the length
of the install, and nothing clones the holder out of it.

**The decisions take the token, not the kind.** `HolderKind` is a public
enum any module can name, so neither reader of the holder takes one.
`MaskIn.holder` (unit 4b) is `Option<&LocalSignHolder>`, borrowed from
`params.start`. `LocalHold.sign_holder` is `Option<HeldSign>`; `HeldSign`,
in `pcb_hold.rs`, has a private field, derives neither `Clone` nor
`Copy`, and its one constructor is `pub(crate) fn of(&LocalSignHolder)`.
A thread gets no `HeldSign`: `inherit` copies every field of `LocalHold`
save `sign_holder` (condition 1, [mark](0006-clang-lld-image-bound-plan-mark.md)),
and `holds` reads the record of the process, `current_process_id`, so a
window thread of the Terminal is held as the Terminal.
A kernel module may name the token
([`admit.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs#L31 "crate::userspace"))
but cannot make one, so `copy.rs` and `local_finish.rs`, holding none,
can pass only `None`. The pure `sign_mask::cleared` and the pure clause
of `tool_parent` still take a `HolderKind`, so a proof crate mounts them;
the glue test pins their one caller each to a kind read off a token.

The parent rule this token adds, its files, tests and reverts are on the
[hold](0006-clang-lld-image-bound-plan-hold.md) page.
