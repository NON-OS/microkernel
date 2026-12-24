# capsule_stage_page

The image of one page that the ADR 0004 stage tests ask the installer to
load, nine in a second for the rate, found in the store as
`/capsules/stage_page`. A development test: only a development seal enrolls
it, and only the store of the stage lane carries it ([Capsule.mk](Capsule.mk),
`mk/43-store-stage.mk`).

## What it is

Its whole ELF fits in 4 096 bytes, so a load stages one frame and many fit
in a second under the read budget of the installer. It links no library and
makes one call, MkExit with status 0 ([`main.rs`](src/main.rs), `_start`).

## Who loads it

The stage tests of `capsule_attack`: `stage_rate.rs`, `stage_tail.rs` and
`served_alias_load.rs`.

## Authority

```text
CAPSULE_REQUIRED_CAPS = 0x19   CoreExec | IPC | Memory, what any spawn asks
CAPSULE_IPC_PEERS     =        none: it sends to nothing
```

## Verification

The stage lane (`nonos-ci/attack_suite/stage_lines.py`) reads the kernel's
`[STAGE]` lines of each load of it. Not run on hardware.
