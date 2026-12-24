# capsule_stage_pad

The image of 16 MiB that the ADR 0004 stage tests ask the installer to load,
found in the store as `/capsules/stage_pad`. A development test: only a
development seal enrolls it, and only the store of the stage lane carries it
([Capsule.mk](Capsule.mk), `mk/43-store-stage.mk`).

## What it is

Its ELF is just under the open bound, so one load of it stages 4 096
frames, the most an open or spawn parent may stage. The size is real: the
pad is patterned bytes in a loaded read-only section, read by the code, so
the linker keeps them ([`main.rs`](src/main.rs), `PAD`, `PAD_BYTES`).

Its one call is MkExit: status 0 when the last byte of the pad reads as
written, 1 otherwise ([`main.rs`](src/main.rs), `_start`).

## Who loads it

The stage tests of `capsule_attack` (`stage_parent_kill.rs`, `load_flood.rs`)
and `capsule_spawn_proof` (`stage_kill.rs` and the rest), and the broker
kill of [capsule_stage_reaper](../capsule_stage_reaper/README.md).

## Authority

```text
CAPSULE_REQUIRED_CAPS = 0x19   CoreExec | IPC | Memory, what any spawn asks
CAPSULE_IPC_PEERS     =        none: it sends to nothing
```

## Verification

The stage lane (`nonos-ci/attack_suite/stage_lines.py`) reads the kernel's
`[STAGE]` lines of each load of it. Not run on hardware.
