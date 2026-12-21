# ADR 0006, plan: the holder token of LocalSign

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
4a, trust path, built in the files this page cites by line. Built is not
booted: every answer below is a host test or a prediction.

## Unit 4a: `LocalSignHolder` (T4) and the parent it admits

LocalSign reaches a process by its spec: the install role of the
Linux personality
([`roles.rs:42`](../src/userspace/capsule_linux/roles.rs#L42 "LocalSign")),
the Terminal on a development kernel
([`src/userspace/capsule_terminal/spawn.rs:61`](../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps")),
and spawn_proof
([`spawn.rs:63`](../src/userspace/capsule_spawn_proof/spawn.rs#L63 "LocalSign")).
The role is a `const`
([`roles.rs:35`](../src/userspace/capsule_linux/roles.rs#L35 "INSTALL")),
its spec a local built per call
([`role_spawn.rs:48`](../src/userspace/capsule_linux/role_spawn.rs#L48 "CapsuleSpecVerified")),
so neither its address nor its name is an identity.

**The type.** [`sign_holder.rs`](../src/userspace/sign_holder.rs#L30 "LocalSignHolder")
under `src/userspace/` holds `pub(crate) struct LocalSignHolder { kind: HolderKind }`,
its field private, deriving neither `Clone`, `Copy` nor `Default`, with three
constructors, [`linux_install`](../src/userspace/sign_holder.rs#L36 "linux_install"),
[`terminal`](../src/userspace/sign_holder.rs#L42 "terminal") and
[`spawn_proof`](../src/userspace/sign_holder.rs#L47 "spawn_proof"), each
`pub(in crate::userspace)`, and
[`kind(&self)`](../src/userspace/sign_holder.rs#L52 "kind"), `pub(crate)`.
[`HolderKind`](../src/security/local_build/holder_kind.rs#L24 "HolderKind")
is a plain enum of the three in the pure `holder_kind.rs` under
`src/security/local_build/`, so a proof crate mounts it without the token.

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
The glue test of the hold page pins each constructor to its call sites,
and the source pin of the [pin](0006-clang-lld-image-bound-plan-hold-pin.md)
page is the guard against `unsafe` code, which can forge a token from a
byte; those are tests, not rules of the type, and are put to the review.

**How it travels.** By value, as an argument, then inside the
[`src/kernel_core/process_spawn/capsule_spawn/runner/start.rs:33`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L33 "Start")
of unit 3, as its field
[`src/kernel_core/process_spawn/capsule_spawn/runner/start.rs:35`](../src/kernel_core/process_spawn/capsule_spawn/runner/start.rs#L35 "holder");
never in a spec, a `static`, a manifest or a process record:

- the install role: [`spawn_role`](../src/userspace/capsule_linux/role_spawn.rs#L41 "spawn_role")
  takes `Option<LocalSignHolder>` as a third argument and moves it into
  the `Start`.
  [`spawn_install_role`](../src/userspace/capsule_linux/install.rs#L68 "spawn_install_role")
  in `capsule_linux/install.rs` is the one caller of `linux_install`, used
  by `spawn_install` and `spawn_uninstall`
  ([`install.rs:35`](../src/userspace/capsule_linux/install.rs#L35 "spawn_install"),
  [`install.rs:51`](../src/userspace/capsule_linux/install.rs#L51 "spawn_uninstall")).
  The shared `spawn`
  ([`install.rs:73`](../src/userspace/capsule_linux/install.rs#L73 "fn spawn"))
  serves RUN and TERMINAL and passes `None`, as does the terminal run
  ([`run.rs:44`](../src/userspace/capsule_linux/terminal/run.rs#L44 "spawn_role"));
- the Terminal, at the boot spawn
  ([`src/userspace/capsule_terminal/spawn.rs:86`](../src/userspace/capsule_terminal/spawn.rs#L86 "spawn_terminal_capsule"))
  and each window
  ([`src/userspace/capsule_terminal/spawn.rs:72`](../src/userspace/capsule_terminal/spawn.rs#L72 "spawn_terminal_instance")).
  [`InstanceSpawn`](../src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs#L39 "InstanceSpawn")
  gains no field:
  [`spawn_next_held(app, holder)`](../src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs#L68 "spawn_next_held")
  takes it beside the app, and
  [`spawn_next`](../src/kernel_core/process_spawn/capsule_spawn/instance/spawn.rs#L52 "spawn_next")
  calls it with `None`, so the 12 files other than the Terminal that
  build an `InstanceSpawn` do not change and pass none;
- `spawn_spawn_proof_capsule`
  ([`src/userspace/capsule_spawn_proof/spawn.rs:70`](../src/userspace/capsule_spawn_proof/spawn.rs#L70 "LocalSignHolder")).

Three constructors, four call sites (amendment A2). `spawn_verified_start`
owns the `Start`; `InstallParams` holds it for the length of the install,
and nothing clones the holder out of it.

**The decisions take the token, not the kind.** `HolderKind` is a public
enum any module can name, so neither reader of the holder takes one.
`MaskIn.holder` (unit 4b) is `Option<&LocalSignHolder>`, borrowed from
`params.start`. `LocalHold.sign_holder`
([`pcb_hold.rs:55`](../src/process/core/pcb_hold.rs#L55 "sign_holder")) is
a private `Option<HeldSign>`;
[`HeldSign`](../src/process/core/pcb_hold.rs#L60 "HeldSign"), private to
`pcb_hold.rs`, derives neither `Clone` nor `Copy`, and is built only by
[`record_holder(&LocalSignHolder)`](../src/process/core/pcb_hold.rs#L97 "record_holder"),
the one writer, and read only by
[`holder_kind`](../src/process/core/pcb_hold.rs#L102 "holder_kind"), so no
code moves a held kind from one record to another.
A thread gets no `HeldSign`:
[`inherit_from`](../src/process/core/pcb_hold.rs#L80 "inherit_from")
copies every field of `LocalHold` save `sign_holder` (condition 1,
[mark](0006-clang-lld-image-bound-plan-mark.md)), and `holds` reads the
record of the process, `current_process_id`, so a window thread of the
Terminal is held as the Terminal.
A kernel module may name the token
([`admit.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs#L31 "crate::userspace"))
but cannot make one, so `copy.rs` and `local_finish.rs`, holding none,
can pass only `None`. The pure `sign_mask::cleared` (unit 4b) and the
pure clause `tool_parent` asks,
[`starts_tools`](../src/security/local_build/holder_kind.rs#L36 "starts_tools"),
take a `HolderKind`, so a proof crate mounts them; the glue test pins
their one caller each to a kind read off a token.

The parent rule this token adds is on the
[hold](0006-clang-lld-image-bound-plan-hold.md) page, and its files, tests
and reverts on the [pin](0006-clang-lld-image-bound-plan-hold-pin.md) page.
