# ADR 0013: init becomes the root task

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It moves the boot plan of `src/userspace/init` out of ring 0 into the first capsule, which receives the boot capabilities; the kernel keeps spawn and the admission check.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 98138219d. A sentence marked "proposed" describes code that does not exist. A count comes with the command that produced it.

## Context

Init runs in ring 0. The kernel enters it at the end of boot ([`src/kernel_core/init/entry/microkernel_main.rs:83`](../src/kernel_core/init/entry/microkernel_main.rs#L83 "run_init")), and it spawns the services in a fixed order: ramfs first ([`src/userspace/init/entry.rs:32`](../src/userspace/init/entry.rs#L32 "spawn_ramfs")), then the drivers ([`:35`](../src/userspace/init/entry.rs#L35 "spawn_drivers")), up to the apps ([`:40`](../src/userspace/init/entry.rs#L40 "spawn_apps")). Its files hold 4,157 code lines, 2,314 of them in `spawn_plan` (`grep -cvE '^\s*(//|$)'` over `src/userspace/init`, d92fe4b52, 2026-12-20).

## What the code does today

1. **Every boot spawn passes the admission check.** An enrolled image is held to its attestation gate with the capabilities it asks for ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:82`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L82 "attest_gate")).
2. **The plan reads kernel state directly**: the hardware inventory, the bring-up state, the process table and the service lifecycle, by Rust calls (`grep -rhoE 'crate::[a-z_]+::[a-z_]+' src/userspace/init`).
3. **Product requests end at init** (ADR 0012, items 2 and 3 of the code today).

## Decision

Proposed:

1. **A root task.** The kernel starts one capsule, `capsule_root`, from the boot image, admitted like every other, and hands it the boot capabilities: spawn of the boot slots, the device list, the lifecycle notifications of its children, and the service names it must register.
2. **The plan moves.** `spawn_plan`, `app_choice`, `instance_spawn`, `linux_jobs`, `prove_job` and `supervisor` move to the root task and read the same facts through calls that exist (the device list) or that the capability object model provides (notifications for child exit).
3. **The kernel keeps** the start of the root task, spawn, the measurement and attestation gate of every image, the capability grants by manifest, and the device grants of the broker until ADR 0016 splits them.
4. **Proofs and selftests at boot** (`run_spawn_proof`, `run_std_proof` and the rest of `entry.rs`) become entries of the root task plan; their capsules are unchanged.

## Why the kernel no longer trusts the answer

- A bug in the root task runs in ring 3: it cannot write kernel memory, and it reaches other capsules only through the capabilities it was given.
- Its answer is a choice of what to start and when. The kernel decides whether each image may run, by its own measurement, and what it may hold, by its manifest. A wrong plan can leave a machine without a service; it cannot start an image the kernel would refuse, nor give one more than its manifest.
- The root task holds wide capabilities, so its availability matters: it restarts what dies. That is a liveness duty, not a trust the kernel places in its answers.

## Limits

- This depends on notifications and capability transfer of the object model and on the device list; it is 0.9.5 work.
- Device assignment stays in the broker until ADR 0016; the root task asks for a driver, not for a device.
- Spawn child limits and kill denial stay in the kernel, unchanged by this record.
- The count that leaves ring 0 is measured per unit, never promised.

## Check it yourself

- `python3 tools/nonos-tcb --by-module` before and after each unit.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, the proof crates that mount init files (`python3 -m tools.nonos_proofs_affected --base origin/main --list`), a booted run to the City on Nil with every runtime suite of `docs/release/0.9.4/runtimes-booted.md` at its recorded count.
