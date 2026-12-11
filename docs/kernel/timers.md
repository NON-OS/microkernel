# Timers and clocks

Which hardware counters the NONOS kernel reads, how it learns their rate, where the scheduler tick comes from, and what each time system call returns.

## The sources at a glance

| Source | What NONOS uses it for |
|---|---|
| CPU cycle counter, read by `read_time_counter` (`src/arch/time_counter.rs:26-30`) | all elapsed time; the TSC on x86_64, `CNTPCT_EL0` on aarch64 |
| Local APIC timer, at `TICK_HZ` (`src/arch/x86_64/interrupt/apic/preemption/install.rs:29`) | the 100 Hz tick on every CPU |
| PIT, through `calibrate_with_pit` (`src/arch/x86_64/time/tsc/calibration/pit.rs:28-29`) | measuring the TSC rate when CPUID does not give it |
| ACPI PM timer, through `calibrate_with_pm_timer` (`src/arch/x86_64/time/tsc/calibration/pmtimer.rs:45`) | measuring the TSC rate once the ACPI tables are read |
| CMOS real-time clock, through `unix_timestamp` (`src/arch/wall_clock.rs:28-36`) | the date at boot when the loader gave none, and the `MkTimeRtc` call |
| HPET, found by `detect_hpet` (`src/arch/x86_64/time/hpet.rs:49`) | nothing on the boot path in this release |

## Elapsed time

Elapsed time is counter ticks since an anchor, divided by the rate of the counter. `anchor` latches the rate and the current reading once, early in `init_core_systems` (`src/time/boot.rs:34-38`, `src/boot/main/core_init/init_core_systems.rs:31-35`). `now_ns` multiplies in 128 bits, so it does not wrap, and `ticks_since_anchor` saturates at zero, so a counter read below the anchor counts as no time passed (`src/time/now.rs:36-48`, `src/time/boot.rs:43-45`). Until a rate is known, `now_ns` divides by the assumed rate below; the rate is filled once and then never replaced.

`timestamp_millis` is `now_ns` in milliseconds, and it is the unit of every sleep deadline and timeout in the kernel, the [futex](futex.md) included (`src/time/units.rs:23-28`).

## Learning the counter rate

A PC has no register that states the TSC rate for every part. `time_counter_hz` tries CPUID, then the PIT (`src/arch/time_counter.rs:39-52`); the ACPI step adds a third source later, and a fixed guess is the last resort:

1. CPUID leaves 0x15 and 0x16, read by `get_cpuid_frequency` and accepted between `MIN_FREQUENCY`, 100 MHz, and `MAX_FREQUENCY`, 10 GHz (`src/arch/x86_64/time/tsc/calibration/cpuid.rs:28-41`, `src/arch/x86_64/time/tsc/constants.rs:26-28`). AMD parts and older Intel parts report no rate.
2. A measurement against the fixed 1.193182 MHz of the PIT `PIT_FREQUENCY`: five samples of 50 ms, at least three good ones, and the median wins (`src/arch/x86_64/time/tsc/calibration/pit.rs:28-114`). Every wait is bounded in TSC ticks, so a PIT that is gated off ends the attempt instead of hanging the boot.
3. Once the ACPI tables are parsed, `calibrate_against_pm_timer` measures against the 3.579545 MHz ACPI PM timer if no rate is known yet (`src/boot/main/core_init/acpi_tables.rs:46-62`). It prints `[TIMER] TSC measured against the ACPI PM timer: N MHz`. `set_counter_hz_if_unknown` only fills an empty rate and never replaces one already latched (`src/time/boot.rs:52-58`).
4. With no reference at all, the rate is `ASSUMED_HZ`, 2.5 GHz (`src/time/now.rs:29`), and the [serial console](../overview/glossary-rollback-index.md#serial-console) says `[TIMER] no TSC reference (CPUID, PIT, PM timer); rate is a guess`. Time then runs at the wrong speed, but it runs.

On aarch64 the rate is read from `CNTFRQ_EL0` and is exact.

The loader adds one more figure. `estimate_tsc_frequency` counts TSC ticks across a 10 ms firmware stall, with 2 GHz when that fails, and passes the result in the handoff (`nonos-bootloader/src/handoff/prepare/security/estimate_tsc_frequency.rs:19-28`).

Three kernel modules keep a rate of their own. All three read the same counter, but they can hold different rates:

| Module | Used for | Where its rate comes from |
|---|---|---|
| `crate::time` | elapsed time, sleeps, timeouts and the scheduler | the order above |
| `sys::clock` | the wall clock and `MkTimeMonotonic` | the estimate of the loader, then the rate of `sys::timer::tsc`, then a fresh CPUID or PIT measurement, through `resolve_tsc_hz` (`src/sys/clock/core/init.rs:26-51`) |
| `sys::timer::tsc` | short hardware waits, such as the shootdown deadline read through `tsc_frequency` (`src/memory/paging/manager/shootdown/wait.rs:32`) | CPUID or the PIT in `init_default`, else 2.5 GHz (`src/sys/timer/tsc/init.rs:26-58`); a PM timer measurement replaces that guess through `TSC_FREQ_HZ` (`src/boot/main/core_init/acpi_tables.rs:51-53`) |

The pickers and the TSC arithmetic are compiled into the `clock_resolve_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate), starting with the `resolve` module (`userland/clock_resolve_proofs/src/lib.rs:6-7`). It passes its 16 tests on this commit.

## The tick

`install_on_bsp` registers the timer handler and programs the boot the local APIC timer of CPU at 100 Hz, and each other CPU calls `install_on_ap` for its own (`src/arch/x86_64/interrupt/apic/preemption/install.rs:29-42`). A failure on the boot CPU stops the boot with `preemption timer install failed`.

`setup_timer` puts the timer in periodic mode with a divider of 16 and prints `[APIC] Setting up timer at 100 Hz` (`src/sys/apic/local/timer.rs:32-51`). Its count comes from `calibrate_lapic_ticks_per_ms`, which lets the timer run against a 10 ms TSC window (`src/sys/apic/local_calibrate/calibrate_lapic_ticks_per_ms.rs:30-41`). The result is clamped between `LAPIC_TICKS_PER_MS_MIN`, 500, and `LAPIC_TICKS_PER_MS_MAX`, 60 000, per millisecond (`src/sys/apic/local_calibrate/consts.rs:48-49`). The TSC rate it trusts comes from `accurate_tsc_hz`: CPUID when it lies between 300 MHz and 6 GHz, else the timer module rate in that band, else 2 GHz (`src/sys/apic/local_calibrate/accurate_tsc_hz.rs:22-35`).

Each tick enters `timer_tick`, which signals end-of-interrupt to the local APIC first, so the timer keeps firing while a switch runs another task (`src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs:30-39`). Then `on_timer_interrupt` runs (`src/interrupts/timer/tick.rs:21-76`):

1. It records the tick time of this CPU in its per-CPU block.
2. On the boot CPU only, it advances the tick count of the machine.
3. It runs the scheduler tick, wakes sleepers whose deadline passed, and finishes deferred wakes.
4. On the boot CPU only, it runs the paced work.
5. If the tick interrupted user mode and a reschedule is due, it switches; see [scheduler and SMP](scheduler-and-smp.md).

The paced work in `paced_work` runs alarms and polls the ACPI power button every 10 ticks, updates the load averages every `LOAD_SAMPLE_TICKS`, 500 ticks, and, in kernels built with `nonos-arch-iommu`, polls the [IOMMU](iommu.md) for faults (`src/interrupts/timer/clock.rs:32-58`).

## Keeping the tick alive in idle

An idle CPU halts and waits for the next tick. The idle-timer code records that on parts with C1E an enhanced halt can stop the local APIC timer, and the tick with it. The idle-timer `init` handles this at boot (`src/arch/x86_64/interrupt/apic/idle_timer/init.rs:26-47`):

- If CPUID reports ARAT, the timer runs in every C-state and `hlt` loses no timer interrupt.
- Otherwise, on Intel, it clears the C1E enable bit in `MSR_IA32_POWER_CTL`, `0x1FC` (`src/arch/x86_64/interrupt/apic/idle_timer/consts.rs:22-23`).
- Otherwise `halt_safe` reports false and the idle loop spins instead of halting, which costs power and keeps the tick.

## Wall clock and the time calls

At boot `sys::clock` takes its epoch from the UEFI time of the loader, else from the RTC reading of the timer module, else from the RTC directly, through `resolve_epoch_ms` (`src/sys/clock/core/init.rs:43-51`). `unix_ms` is that epoch plus the elapsed time plus a correction offset (`src/sys/clock/core/time.rs:51-62`).

| Call | Number | Returns |
|---|---|---|
| `MkTimeMillis` | `0x534D544D` | the wall clock in Unix milliseconds; -61 until the clock has a rate and an epoch |
| `MkTimeMonotonic` | `0x4E4F4D4D` | milliseconds since boot, never adjusted, so it never goes backwards |
| `MkTimeRtc` | `0x5452544D` | the RTC date and time as year, month, day, hour, minute, second; -61 with no RTC |
| `MkTimeAdjust` | `0x4441544D` | sets the correction so the wall clock reads `correct_ms`; -22 for a value before 2025-01-01 or after 2100-01-01 |

The numbers are the [syscall tags](../overview/glossary-stark-proof.md#syscall-tag) `SYS_TIME_MILLIS`, `SYS_TIME_MONOTONIC`, `SYS_TIME_RTC` and `SYS_TIME_ADJUST` (`src/syscall/microkernel/numbers/ipc_process.rs:50-53`). The handlers are `sys_time_millis`, `sys_time_monotonic`, `sys_time_rtc` and `sys_time_adjust` (`src/syscall/microkernel/time.rs:33-95`). The first three need only a valid token. `MkTimeAdjust` needs the `TimeSet` [capability](../overview/glossary-boot-root-record.md#capability), checked by `can_set_time` (`src/syscall/contract/cap_table/mk_proc.rs:36`, `abi/syscalls.toml:850-854`). The kernel has no network time client of its own; a [capsule](../overview/glossary-boot-root-record.md#capsule) that holds `TimeSet` can correct the clock.

## Present but not used

- The HPET code in `detect_hpet` maps the block the ACPI HPET table names and checks that it answers like one (`src/arch/x86_64/time/hpet.rs:30-74`). The timer setups that would use it, such as `init_with_acpi` (`src/arch/x86_64/api.rs:31-37`) and the timer module `init` (`src/arch/x86_64/time/timer/init.rs:33-40`), are not called on the boot path.
- `src/nonos_time` is not part of the kernel crate: the module list ending in `usercopy` and `userspace` has no entry for it (`src/lib.rs:58-83`).
- The local APIC timer runs in periodic mode. The TSC-deadline mode in `timer_enable` is not what `setup_timer` uses (`src/arch/x86_64/interrupt/apic/timer_ops.rs:28-37`).

## Limits

- The tick is fixed at 100 Hz on every CPU, idle or not. There is no tickless idle.
- Sleep deadlines are checked once per tick, so a sleep can end up to one tick, 10 ms, after its deadline.
- When no reference timer answers, every duration is off by the ratio between the real rate and 2.5 GHz.
- When only the PM timer answers, elapsed time up to that measurement was counted at 2.5 GHz. The measured rate then applies to the whole count, so elapsed time steps once, forward or back, early in boot.
- The wall clock is only as right as the loader UEFI time or the RTC until a capsule corrects it.

## See also

- [Scheduler and SMP](scheduler-and-smp.md)
- [Futex](futex.md)
- [Boot handoff](boot-handoff.md)
- [System calls](syscalls.md)
- [Capabilities](capabilities.md)
- [Platform drivers](../drivers/platform.md)
- [ABI: system calls](../abi/syscalls.md)
