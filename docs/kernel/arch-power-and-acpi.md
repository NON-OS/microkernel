# Architecture helpers: power and ACPI

How `src/arch/power` hands the machine to the firmware to shut down or reboot, and the ACPI capsule calls that compile on every target; part of [Architecture helpers](arch-helpers.md) in [The kernel](README.md).

## Leaving the machine

`src/arch/power` puts ACPI and PSCI behind one call and is crate-private: `security::zerostate` is its only caller, so the wipe cannot be skipped by reaching past it to the firmware ([`src/arch/power/mod.rs:17-21`](../../src/arch/power/mod.rs#L17-L21 "security::zerostate")). It exports `enter`, `PowerOff`, `prepare` and `enter_prepared` ([`src/arch/power/mod.rs:27-29`](../../src/arch/power/mod.rs#L27-L29 "enter_prepared")).

`PowerOff` has two values, `Shutdown` and `Reboot` ([`src/arch/power/kind.rs:24-30`](../../src/arch/power/kind.rs#L24-L30 "PowerOff")). Both get the same treatment on the way out, since a warm reset keeps DRAM powered and its rows readable ([`src/arch/power/kind.rs:21-23`](../../src/arch/power/kind.rs#L21-L23 "warm reset")). The shutdown and reboot calls pass one of them ([`src/syscall/dispatch/router/admin/shutdown.rs:29`](../../src/syscall/dispatch/router/admin/shutdown.rs#L29 "PowerOff::Shutdown"), [`src/syscall/dispatch/router/admin/reboot.rs:30`](../../src/syscall/dispatch/router/admin/reboot.rs#L30 "PowerOff::Reboot")), and so does the ACPI event path for a power-off ([`src/syscall/microkernel/acpi/event_act.rs:50`](../../src/syscall/microkernel/acpi/event_act.rs#L50 "PowerOff::Shutdown")).

## `enter`

`enter(off)` never returns. A power routine that could return would leave a path that runs on after the machine was meant to be gone, so where the firmware call fails the CPU is parked instead ([`src/arch/power/enter.rs:22-29`](../../src/arch/power/enter.rs#L22-L29 "enter")).

| Architecture | `Shutdown` | `Reboot` |
|---|---|---|
| x86_64 | ACPI `shutdown`, then `halt_loop` ([`src/arch/power/enter.rs:33-35`](../../src/arch/power/enter.rs#L33-L35 "shutdown"), [`src/arch/power/enter.rs:40`](../../src/arch/power/enter.rs#L40 "halt_loop")) | ACPI `reboot`, then `halt_loop` ([`src/arch/power/enter.rs:36-38`](../../src/arch/power/enter.rs#L36-L38 "reboot")) |
| aarch64 | PSCI `system_off` ([`src/arch/power/enter.rs:45`](../../src/arch/power/enter.rs#L45 "system_off")) | the Apple watchdog restart, then PSCI `system_reset` for a machine without one or when it does not restart ([`src/arch/power/enter.rs:46-51`](../../src/arch/power/enter.rs#L46-L51 "system_reset")) |
| other | `halt_loop` ([`src/arch/power/enter.rs:54-58`](../../src/arch/power/enter.rs#L54-L58 "halt_loop")) | `halt_loop` |

The zero state terminate path calls `enter` last, after the leave phase, the stop of the other CPUs and the shutdown wipe ([`src/security/zerostate/terminate.rs:60-76`](../../src/security/zerostate/terminate.rs#L60-L76 "zerostate_shutdown_wipe")).

## The prepared soft-off of the panic path

The panic path wipes the heap before it powers off and may take no lock once the wipe has begun, so it reads what soft-off needs first ([`src/arch/power/prepared.rs:17-21`](../../src/arch/power/prepared.rs#L17-L21 "panic path")).

- `prepare` tries the lock of the ACPI tables without waiting. On x86_64 it reads the soft-off data through `prepare_shutdown`; a panic raised while the lock is held gets no soft-off, and the machine is wiped and halted instead ([`src/arch/power/prepared.rs:29-39`](../../src/arch/power/prepared.rs#L29-L39 "try_with_data")).
- `enter_prepared` powers off from that data with no lock, no allocation and no log. x86_64 calls `shutdown_prepared` when there is data and then halts; aarch64 calls PSCI `system_off`; other targets halt ([`src/arch/power/prepared.rs:41-61`](../../src/arch/power/prepared.rs#L41-L61 "enter_prepared")).

`panic_wipe_and_off` calls `prepare` first and `enter_prepared` last ([`src/security/zerostate/panic_wipe.rs:48-49`](../../src/security/zerostate/panic_wipe.rs#L48-L49 "prepare"), [`src/security/zerostate/panic_wipe.rs:76`](../../src/security/zerostate/panic_wipe.rs#L76 "enter_prepared")).

## ACPI capsule calls on every target

Only x86_64 runs the ACPI capsule. `acpi_capsule.rs` keeps its calls callable on every target, so process teardown and the init loop stay one path; elsewhere nothing is held ([`src/arch/acpi_capsule.rs:17-21`](../../src/arch/acpi_capsule.rs#L17-L21 "acpi_only")).

| Function | On x86_64 | Called from |
|---|---|---|
| `acpi_capsule_exit(pid)` | Gives back the holds of the ACPI capsule and disarms its events, with the Global Lock if it held it ([`src/arch/acpi_capsule.rs:29-38`](../../src/arch/acpi_capsule.rs#L29-L38 "acpi_capsule_exit")) | Process exit, for every pid, before the devices of any thread go ([`src/process/exit/devices.rs:27-30`](../../src/process/exit/devices.rs#L27-L30 "acpi_capsule_exit")) |
| `acpi_from_init` | Serves the wiped power-off for a button press read in the gap, or for a critical watch whose grace ran out with no reading since ([`src/arch/acpi_capsule.rs:40-45`](../../src/arch/acpi_capsule.rs#L40-L45 "serve_from_init")) | The init supervisor loop ([`src/userspace/init/supervisor/loop_impl.rs:65`](../../src/userspace/init/supervisor/loop_impl.rs#L65 "acpi_from_init")) |
| `acpi_first_pass_wait(spawned)` | Lets the drivers wait, bounded, for the first publish pass of the capsule ([`src/arch/acpi_capsule.rs:47-55`](../../src/arch/acpi_capsule.rs#L47-L55 "first_pass_wait")) | The ACPI spawn plan, with whether the capsule was spawned ([`src/userspace/init/spawn_plan/platform_acpi.rs:28-31`](../../src/userspace/init/spawn_plan/platform_acpi.rs#L28-L31 "acpi_first_pass_wait")) |
| `acpi_power_button_tick(ticks)` | Polls the fixed power button ([`src/arch/acpi_capsule/power.rs:19-25`](../../src/arch/acpi_capsule/power.rs#L19-L25 "acpi_power_button_tick")) | The paced clock work, every 10 ticks ([`src/interrupts/timer/clock.rs:43-46`](../../src/interrupts/timer/clock.rs#L43-L46 "acpi_power_button_tick")) |
| `acpi_declared` | Battery, AC adapter, lid and the count of thermal zones from the ACPI tables ([`src/arch/acpi_capsule/power.rs:27-37`](../../src/arch/acpi_capsule/power.rs#L27-L37 "acpi_declared")) | The boot census ([`src/hardware/boot_census/gather.rs:92`](../../src/hardware/boot_census/gather.rs#L92 "acpi_declared")) |
| `acpi_tables_declare_battery` | Whether the tables declare a battery, from the kernel scan ([`src/arch/acpi_capsule/power.rs:39-46`](../../src/arch/acpi_capsule/power.rs#L39-L46 "acpi_tables_declare_battery")) | The battery call, which answers `ERRNO_NODEV` when the tables say no battery ([`src/syscall/microkernel/battery.rs:63-64`](../../src/syscall/microkernel/battery.rs#L63-L64 "ERRNO_NODEV")) |

On other targets the first four do nothing ([`src/arch/acpi_capsule.rs:36-37`](../../src/arch/acpi_capsule.rs#L36-L37 "let _ = pid"), [`src/arch/acpi_capsule/power.rs:23-24`](../../src/arch/acpi_capsule/power.rs#L23-L24 "let _ = ticks")) and the last two return `None` ([`src/arch/acpi_capsule/power.rs:35-36`](../../src/arch/acpi_capsule/power.rs#L35-L36 "None")).

## The platform gates

`gate.rs` says in one place which targets are ACPI platforms and which bind PCI message interrupts ([`src/arch/acpi_capsule/gate.rs:17-22`](../../src/arch/acpi_capsule/gate.rs#L17-L22 "msi_only")). Only `mod` and `use` items go inside the macros, never code, since rustfmt does not format a macro body ([`src/arch/acpi_capsule/gate.rs:23-24`](../../src/arch/acpi_capsule/gate.rs#L23-L24 "rustfmt")).

| Macro | Items kept on | `else` items kept on |
|---|---|---|
| `acpi_only!` | x86_64 ([`src/arch/acpi_capsule/gate.rs:26-29`](../../src/arch/acpi_capsule/gate.rs#L26-L29 "acpi_only")) | every other target |
| `msi_only!` | x86_64 and aarch64 ([`src/arch/acpi_capsule/gate.rs:32-35`](../../src/arch/acpi_capsule/gate.rs#L32-L35 "msi_only")) | every other target |

The microkernel syscall module uses `acpi_only!` to mount the real `acpi` module on x86_64 and `acpi_absent.rs` elsewhere ([`src/syscall/microkernel/mod.rs:16-17`](../../src/syscall/microkernel/mod.rs#L16-L17 "acpi_absent.rs")).
