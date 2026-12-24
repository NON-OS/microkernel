# capsule_stage_reaper

The broker kill of the ADR 0004 stage lane. Once the other stage tests have
ended, it kills the installer, the one process that holds SpawnBroker, while
the kernel stages a load for it, and says so; the lane then reads what the
kernel did with the staged frames. A development test: the kernel starts it
under `nonos-capsule-stage-reaper`, which needs `nonos-staged-load`, only the
stage lane builds it, and no store carries it ([Capsule.mk](Capsule.mk)).

## What it does

1. Waits until `capsule_attack` and `spawn_proof`, whose stage tests load
   through the installer, have ended, then for the installer itself
   ([`wait.rs`](src/wait.rs), [`appear.rs`](src/appear.rs)).
2. Asks the installer for one load of `stage_pad` by name, from a thread of
   its own ([`wire.rs`](src/wire.rs), [`reap.rs`](src/reap.rs)).
3. Once the free frames, read through MkProcStat, fall by half a run, kills
   the installer with MkKill and prints the note that names its pid
   ([`procs.rs`](src/procs.rs), [`line.rs`](src/line.rs)).

The free count only times the kill: the frames come back with the address
space of the installer whatever the books did, so the reaper claims none.

## Authority

```text
CAPSULE_REQUIRED_CAPS = 0x2000019
  CoreExec, IPC (the load request), Memory (the asking thread's stack),
  ProcessControl (MkKill of the installer, and the names in MkProcStat
  unredacted)
CAPSULE_OPTIONAL_CAPS = 0x100
  Debug (its lines)
CAPSULE_IPC_PEERS     = installer
```

`spawn_proof` and `attack` are process names it looks for, never services
it sends to; `power` is named by libc's restart, which it never calls
(`nonos-ci/ipc_peers.py`, `OFF_LIST`).

## Verification

The stage lane (`nonos-ci/attack_suite/stage_lines.py`) passes when the
kernel prints `[STAGE] orphan pid=` of the installer after the note, then an
idle line with every entry and frame given back. The proofs of the stage
books run its wait on the host with a clock of their own. Not run on
hardware.
