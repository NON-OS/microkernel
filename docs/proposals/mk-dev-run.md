# MkDevRun: running a program this machine built, from the Terminal

Status: design proposal, planned for 0.9.5. Nothing here is built. Release row O-K14 in
[docs/release/0.9.4/os.md](../release/0.9.4/os.md) tracks it.

## The question

`nonos dev run` should start a program the user has just built with cargo, its standard input and
output joined to the Terminal the way the output of a tool is. Two ways exist today:

- `MkProcSpawn` local form (`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs`)
  starts a program carrying the tag of this machine over exactly its image and the caps it asks for,
  as a child of the caller, with caps held to `LOCAL_CEILING` and to those of the caller itself
  (`src/security/local_build/rules_admit.rs`). The caller needs ProcessSpawn.
- Making the tag needs LocalSign (`MkLocalSign`, `src/syscall/microkernel/local_sign.rs`).

The Terminal holds neither, by design: a Terminal that could tag and start anything inside the
ceiling would carry the whole local-build tier in one capsule.

## The call

`MkDevRun(elf, start_tag, caps)`, shaped like `MkToolRun`:

1. `start_tag` must verify, under this machine local-build root, for exactly `elf` and `caps`.
   The kernel runs the check `MkLocalVerify` runs; a tag over other caps, or another image, is
   refused.
2. `caps` must lie inside `LOCAL_CEILING` and inside the caps of the caller itself. The rule is
   `local_admit` as the local form applies it now; no new rule is written.
3. The child starts in the local form, parented to the caller, never at system tier, its file root
   no wider than those of the caller.
4. Standard input and output are routed to the caller as `MkToolRun` routes those of a tool.

The tag itself comes from a narrow call, `MkDevTag(elf, caps)`, that tags only bits the caller
itself holds inside `LOCAL_CEILING`. It needs no LocalSign: it cannot mint a tag wider than the
caller already is, so the rights of the Terminal itself never widen.

## Why not the alternatives

- **The Terminal holds LocalSign and ProcessSpawn.** That widens the Terminal to the whole local
  tier: anything it is tricked into building and tagging, it can also start.
- **A signer capsule holding LocalSign.** It moves the same authority into a new capsule, one more
  service to confine and audit, with an IPC protocol of its own between it and the Terminal.

`MkDevRun` keeps every rule where it already is (`local_admit`, `LOCAL_CEILING`, the
parenting of the local form) and adds one entry point and one narrow tagger.

## What it costs

- Two syscalls, each with its capability gate in `src/syscall/contract/cap_table`, its ABI row,
  and its Lean statements, which FORMAL is told of before the push.
- A fuzz target for each argument parser, listed in `fuzz/targets.json`.
- kernel_proofs tests of the admission: a tag over other caps, caps past the ceiling, caps past
  those of the caller, and a system-tier ask, each refused.
- The Terminal command `nonos dev run` uses the plain local form today
  (`userland/capsule_terminal/src/command/builtin/dev/start.rs`), so a release Terminal, holding no
  ProcessSpawn, is refused; it switches to `MkDevRun` by changing one call.

## Open

- Whether `MkDevTag` should need the yes of the user at the console the first time in a session, as
  `nonos dev grant` does.
