# Architecture helpers: power and ACPI

How `src/arch/power` hands the machine to the firmware to shut down or reboot, and the ACPI capsule calls that compile on every target; part of [Architecture helpers](arch-helpers.md) in [The kernel](README.md).

## Leaving the machine

`src/arch/power` puts ACPI and PSCI behind one call and is crate-private: `security::zerostate` is its only caller, so the wipe cannot be skipped by reaching past it to the firmware ([`src/arch/power/mod.rs:17-21`](../../src/arch/power/mod.rs#L17-L21 "security::zerostate")). It exports `enter`, `PowerOff`, `Prepared`, `prepare`, `prepare_waiting` and `enter_prepared` ([`src/arch/power/mod.rs:32`](../../src/arch/power/mod.rs#L32 "prepare_waiting")).

`PowerOff` has two values, `Shutdown` and `Reboot` ([`src/arch/power/kind.rs:24-30`](../../src/arch/power/kind.rs#L24-L30 "PowerOff")). Both get the same treatment on the way out, since a warm reset keeps DRAM powered and its rows readable ([`src/arch/power/kind.rs:21-23`](../../src/arch/power/kind.rs#L21-L23 "warm reset")). The shutdown and reboot calls pass one of them ([`src/syscall/dispatch/router/admin/shutdown.rs:29`](../../src/syscall/dispatch/router/admin/shutdown.rs#L29 "PowerOff::Shutdown"), [`src/syscall/dispatch/router/admin/reboot.rs:30`](../../src/syscall/dispatch/router/admin/reboot.rs#L30 "PowerOff::Reboot")), and so does the ACPI event path for a power-off ([`src/syscall/microkernel/acpi/event_act.rs:62`](../../src/syscall/microkernel/acpi/event_act.rs#L62 "PowerOff::Shutdown")).

## `enter`

`enter(off, way, wiped)` never returns. A power routine that could return would leave a path that runs on after the machine was meant to be gone, so where the firmware call fails the CPU is parked instead ([`src/arch/power/enter.rs:45`](../../src/arch/power/enter.rs#L45 "enter")). It leaves from `way`, the soft-off values and the FADT read before the other CPUs stopped (`prepare_waiting`, below), and takes no lock. `wiped` says how much the finished wipe reached.

A machine that would not power off ends in `stranded` ([`src/arch/power/stranded.rs:27-36`](../../src/arch/power/stranded.rs#L27-L36 "stranded")). It leaves on serial why it is still on, `[POWER] the firmware did not enter S5; this CPU is parked`, `[POWER] the ACPI tables gave no way into S5, or could not be read; this CPU is parked`, or `[POWER] PSCI did not power the machine off; this CPU is parked`; then, on serial and on the screen, `It is safe to switch off now.` with how far the wipe went ([`src/arch/power/last_words.rs:33`](../../src/arch/power/last_words.rs#L33 "SAFE")). Only a finished wipe makes the value those words come from, so nothing says so before.

| Architecture | `Shutdown` | `Reboot` |
|---|---|---|
| x86_64 | ACPI `shutdown_prepared`, then `stranded` ([`src/arch/power/enter.rs:53`](../../src/arch/power/enter.rs#L53 "shutdown_prepared")) | ACPI `reboot_from` the FADT read ahead: every reset register, a line on serial when none restarted the machine, then a triple fault ([`src/arch/power/enter.rs:58`](../../src/arch/power/enter.rs#L58 "reboot_from")) |
| aarch64 | PSCI `system_off`, then `stranded` ([`src/arch/power/enter.rs:66`](../../src/arch/power/enter.rs#L66 "system_off")) | the Apple watchdog restart, then PSCI `system_reset` for a machine without one or when it does not restart ([`src/arch/power/enter.rs:73`](../../src/arch/power/enter.rs#L73 "system_reset")) |
| other | `stranded` | `stranded` |

The zero state terminate path ends the machine in one order ([`src/security/zerostate/end_order.rs:49-76`](../../src/security/zerostate/end_order.rs#L49-L76 "end")): the leave phase, the way off read with `prepare_waiting`, interrupts masked, the stop of the other CPUs, the wipe, then `enter`. It prints one line after the stop, one after the wipe and one before the hand-off, so a machine that stays on shows how far it got.

A CPU stops at any instruction and may hold a lock for good, so past the stop no lock is waited for without end. While another CPU may still run a held lock is given up on after a bound, and what needed it is said as skipped; once every other CPU has reported itself halted the lock is taken from its holder ([`src/smp/stop_phase.rs:76`](../../src/smp/stop_phase.rs#L76 "lock")).

## The way off read ahead

Both ways out read what soft-off and a reset need before the other CPUs stop and the wipe begins, and leave from it with no lock taken ([`src/arch/power/prepared.rs:17-21`](../../src/arch/power/prepared.rs#L17-L21 "panic path")).

- `prepare`, for the panic path, tries the lock of the ACPI tables without waiting. On x86_64 it reads the soft-off data through `prepare_shutdown`, and the FADT; a panic raised while the lock is held gets no soft-off, and the machine is wiped and halted instead ([`src/arch/power/prepared.rs:31-43`](../../src/arch/power/prepared.rs#L31-L43 "try_with_data")).
- `prepare_waiting`, for an ordinary power-off or restart, reads the same while the other CPUs still run, waiting for the lock ([`src/arch/power/prepared.rs:45-56`](../../src/arch/power/prepared.rs#L45-L56 "with_data")).

`panic_wipe_and_off` calls `prepare` before it wipes and `enter` last ([`src/security/zerostate/panic_wipe.rs:53`](../../src/security/zerostate/panic_wipe.rs#L53 "prepare"), [`src/security/zerostate/panic_wipe.rs:89`](../../src/security/zerostate/panic_wipe.rs#L89 "enter")).

## ACPI capsule calls on every target

Only x86_64 runs the ACPI capsule. `acpi_capsule.rs` keeps its calls callable on every target, so process teardown and the init loop stay one path; elsewhere nothing is held ([`src/arch/acpi_capsule.rs:17-21`](../../src/arch/acpi_capsule.rs#L17-L21 "acpi_only")).

| Function | On x86_64 | Called from |
|---|---|---|
| `acpi_capsule_exit(pid)` | Gives back the holds of the ACPI capsule and disarms its events, with the Global Lock if it held it ([`src/arch/acpi_capsule.rs:29-38`](../../src/arch/acpi_capsule.rs#L29-L38 "acpi_capsule_exit")) | Process exit, for every pid, before the devices of any thread go ([`src/process/exit/devices.rs:27-30`](../../src/process/exit/devices.rs#L27-L30 "acpi_capsule_exit")) |
| `acpi_from_init` | Serves the wiped power-off for a button press read in the gap, or for a critical watch whose grace ran out with no reading since ([`src/arch/acpi_capsule.rs:49-54`](../../src/arch/acpi_capsule.rs#L49-L54 "serve_from_init")) | The init supervisor loop ([`src/userspace/init/supervisor/loop_impl.rs:67`](../../src/userspace/init/supervisor/loop_impl.rs#L67 "acpi_from_init")) |
| `acpi_first_pass_wait(spawned)` | Lets the drivers wait, bounded, for the first publish pass of the capsule ([`src/arch/acpi_capsule.rs:57-62`](../../src/arch/acpi_capsule.rs#L57-L62 "first_pass_wait")) | The ACPI spawn plan, with whether the capsule was spawned ([`src/userspace/init/spawn_plan/platform_acpi.rs:28-31`](../../src/userspace/init/spawn_plan/platform_acpi.rs#L28-L31 "acpi_first_pass_wait")) |
| `acpi_power_button_tick(ticks)` | Polls the fixed power button ([`src/arch/acpi_capsule/power.rs:19-25`](../../src/arch/acpi_capsule/power.rs#L19-L25 "acpi_power_button_tick")) | The paced clock work, every 10 ticks ([`src/interrupts/timer/clock.rs:43-46`](../../src/interrupts/timer/clock.rs#L43-L46 "acpi_power_button_tick")) |
| `acpi_declared` | Battery, AC adapter, lid and the count of thermal zones from the ACPI tables ([`src/arch/acpi_capsule/power.rs:27-37`](../../src/arch/acpi_capsule/power.rs#L27-L37 "acpi_declared")) | The boot census ([`src/hardware/boot_census/gather.rs:102`](../../src/hardware/boot_census/gather.rs#L102 "acpi_declared")) |
| `acpi_tables_declare_battery` | Whether the tables declare a battery, from the kernel scan ([`src/arch/acpi_capsule/power.rs:50-55`](../../src/arch/acpi_capsule/power.rs#L50-L55 "acpi_tables_declare_battery")) | The battery call, which answers `ERRNO_NODEV` when the tables say no battery ([`src/syscall/microkernel/battery.rs:66-67`](../../src/syscall/microkernel/battery.rs#L66-L67 "ERRNO_NODEV")) |

On other targets the first four do nothing ([`src/arch/acpi_capsule.rs:40-41`](../../src/arch/acpi_capsule.rs#L40-L41 "let _ = pid"), [`src/arch/acpi_capsule/power.rs:23-24`](../../src/arch/acpi_capsule/power.rs#L23-L24 "let _ = ticks")) and the last two return `None` ([`src/arch/acpi_capsule/power.rs:35-36`](../../src/arch/acpi_capsule/power.rs#L35-L36 "None")).

## The platform gates

`gate.rs` says in one place which targets are ACPI platforms and which bind PCI message interrupts ([`src/arch/acpi_capsule/gate.rs:17-22`](../../src/arch/acpi_capsule/gate.rs#L17-L22 "msi_only")). Only `mod` and `use` items go inside the macros, never code, since rustfmt does not format a macro body ([`src/arch/acpi_capsule/gate.rs:25-26`](../../src/arch/acpi_capsule/gate.rs#L25-L26 "rustfmt")).

| Macro | Items kept on | `else` items kept on |
|---|---|---|
| `acpi_only!` | x86_64 ([`src/arch/acpi_capsule/gate.rs:26-29`](../../src/arch/acpi_capsule/gate.rs#L26-L29 "acpi_only")) | every other target |
| `msi_only!` | x86_64 and aarch64 ([`src/arch/acpi_capsule/gate.rs:32-35`](../../src/arch/acpi_capsule/gate.rs#L32-L35 "msi_only")) | every other target |

The microkernel syscall module uses `acpi_only!` to mount the real `acpi` module on x86_64 and `acpi_absent.rs` elsewhere ([`src/syscall/microkernel/mod.rs:16-17`](../../src/syscall/microkernel/mod.rs#L16-L17 "acpi_absent.rs")).
