# Timers and clocks

Which hardware counters the NONOS kernel reads, how it learns their rate, where the scheduler tick comes from, and what each time system call returns.

## The sources at a glance

| Source | What NONOS uses it for |
|---|---|
| CPU cycle counter, read by `read_time_counter` ([`src/arch/time_counter.rs:28-32`](../../src/arch/time_counter.rs#L28-L32 "read_time_counter")) | all elapsed time; the TSC on x86_64, `CNTPCT_EL0` on aarch64 |
| Local APIC timer, at `TICK_HZ` ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:29`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L29 "TICK_HZ")) | the 100 Hz tick on every CPU |
| PIT, through `calibrate_with_pit` ([`src/arch/x86_64/time/tsc/calibration/pit.rs:28-29`](../../src/arch/x86_64/time/tsc/calibration/pit.rs#L28-L29 "calibrate_with_pit")) | measuring the TSC rate when CPUID does not give it |
| ACPI PM timer, through `calibrate_with_pm_timer` ([`src/arch/x86_64/time/tsc/calibration/pmtimer.rs:45`](../../src/arch/x86_64/time/tsc/calibration/pmtimer.rs#L45 "calibrate_with_pm_timer")) | measuring the TSC rate once the ACPI tables are read |
| CMOS real-time clock, through `unix_timestamp` ([`src/arch/wall_clock.rs:29-37`](../../src/arch/wall_clock.rs#L29-L37 "unix_timestamp")) | the date at boot when the loader gave none, and the `MkTimeRtc` call |
| HPET, found by `detect_hpet` ([`src/arch/x86_64/time/hpet.rs:49`](../../src/arch/x86_64/time/hpet.rs#L49 "detect_hpet")) | nothing on the boot path in this release |

## Elapsed time

Elapsed time is counter ticks since an anchor, divided by the rate of the counter. `anchor` latches the rate and the current reading once, early in `init_core_systems` ([`src/time/boot.rs:35-39`](../../src/time/boot.rs#L35-L39 "anchor"), [`src/boot/main/core_init/init_core_systems.rs:34-38`](../../src/boot/main/core_init/init_core_systems.rs#L34-L38 "anchor")). `now_ns` multiplies in 128 bits, so it does not wrap, and `ticks_since_anchor` saturates at zero, so a counter read below the anchor counts as no time passed ([`src/time/now.rs:46-48`](../../src/time/now.rs#L46-L48 "ticks_since_anchor"), [`src/time/boot.rs:43-45`](../../src/time/boot.rs#L43-L45 "ticks_since_anchor")). Until a rate is known, `now_ns` divides by the assumed rate below; the rate is filled once and then never replaced.

`timestamp_millis` is `now_ns` in milliseconds, and it is the unit of every sleep deadline and timeout in the kernel, the [futex](futex.md) included ([`src/time/units.rs:21-26`](../../src/time/units.rs#L21-L26 "now_ns")).

## Learning the rate of the counter

A PC has no register that states the TSC rate for every part. `time_counter_hz` tries CPUID, then the PIT ([`src/arch/time_counter.rs:39-52`](../../src/arch/time_counter.rs#L39-L52 "time_counter_hz")); the ACPI step adds a third source later, and a fixed guess is the last resort:

1. CPUID leaves 0x15 and 0x16, read by `get_cpuid_frequency` and accepted between `MIN_FREQUENCY`, 100 MHz, and `MAX_FREQUENCY`, 10 GHz ([`src/arch/x86_64/time/tsc/calibration/cpuid.rs:22-35`](../../src/arch/x86_64/time/tsc/calibration/cpuid.rs#L22-L35 "MAX_FREQUENCY"), [`src/arch/x86_64/time/tsc/constants.rs:28`](../../src/arch/x86_64/time/tsc/constants.rs#L28 "MAX_FREQUENCY")). AMD parts and older Intel parts report no rate.
2. A measurement against the fixed 1.193182 MHz of the PIT, `PIT_FREQUENCY`: five samples of 50 ms, at least three good ones, and the median wins ([`src/arch/x86_64/time/tsc/calibration/pit.rs:29-114`](../../src/arch/x86_64/time/tsc/calibration/pit.rs#L29-L114 "PIT_FREQUENCY")). Every wait is bounded in TSC ticks, so a PIT that is gated off ends the attempt instead of hanging the boot.
3. Once the ACPI tables are parsed, `calibrate_against_pm_timer` measures against the 3.579545 MHz ACPI PM timer if no rate is known yet ([`src/boot/main/core_init/acpi_tables.rs:46-62`](../../src/boot/main/core_init/acpi_tables.rs#L46-L62 "calibrate_against_pm_timer")). It prints `[TIMER] TSC measured against the ACPI PM timer: N MHz`. `set_counter_hz_if_unknown` only fills an empty rate and never replaces one already latched ([`src/time/late_rate.rs:27-33`](../../src/time/late_rate.rs#L27-L33 "set_counter_hz_if_unknown")).
4. With no reference at all, the rate is `ASSUMED_HZ`, 2.5 GHz ([`src/time/now.rs:29`](../../src/time/now.rs#L29 "ASSUMED_HZ")), and the [serial console](../overview/glossary-rollback-index.md#serial-console) says `[TIMER] no TSC reference (CPUID, PIT, PM timer); rate is a guess`. Time then runs at the wrong speed, but it runs.

On aarch64 the rate is read from `CNTFRQ_EL0` and is exact.

The loader adds one more figure. `estimate_tsc_frequency` counts TSC ticks across a 10 ms firmware stall, with 2 GHz when that fails, and passes the result in the handoff ([`nonos-bootloader/src/handoff/prepare/security/estimate_tsc_frequency.rs:19-28`](../../nonos-bootloader/src/handoff/prepare/security/estimate_tsc_frequency.rs#L19-L28 "estimate_tsc_frequency")).

Three kernel modules keep a rate of their own. All three read the same counter, but they can hold different rates:

| Module | Used for | Where its rate comes from |
|---|---|---|
| `crate::time` | elapsed time, sleeps, timeouts and the scheduler | the order above |
| `sys::clock` | the wall clock and `MkTimeMonotonic` | the loader estimate, then the rate of `sys::timer::tsc`, then a fresh CPUID or PIT measurement, through `resolve_tsc_hz` ([`src/sys/clock/core/init.rs:35-51`](../../src/sys/clock/core/init.rs#L35-L51 "resolve_tsc_hz")) |
| `sys::timer::tsc` | short hardware waits, such as the shootdown deadline read through `tsc_frequency` ([`src/sys/timer/tsc/consts.rs:19`](../../src/sys/timer/tsc/consts.rs#L19 "TSC_FREQ_HZ")) | CPUID or the PIT in `init_default`, else 2.5 GHz ([`src/sys/timer/tsc/init.rs:52-70`](../../src/sys/timer/tsc/init.rs#L52-L70 "init_default")); a PM timer measurement replaces that guess through `TSC_FREQ_HZ` ([`src/boot/main/core_init/acpi_tables.rs:53-55`](../../src/boot/main/core_init/acpi_tables.rs#L53-L55 "TSC_FREQ_HZ")) |

The pickers and the TSC arithmetic are compiled into the `clock_resolve_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate), starting with the `resolve` module ([`userland/clock_resolve_proofs/src/lib.rs:7-8`](../../userland/clock_resolve_proofs/src/lib.rs#L7-L8 "resolve")). It passed its 16 tests on 2026-12-21.

The `sys::timer::tsc` conversions go through `scale` ([`src/sys/timer/tsc/convert.rs:31-36`](../../src/sys/timer/tsc/convert.rs#L31-L36 "scale")). On the extracted code, `scale` never panics: it answers 0 for a zero rate, and otherwise the product divided by the rate in 128 bits, clamped to the largest 64-bit value, so a conversion neither wraps nor divides by zero. Each of `ticks_to_ns`, `ticks_to_us`, `ticks_to_ms`, `us_to_ticks` and `ms_to_ticks` is `scale` of its constant and the rate it loads (`scale_spec`, `verification/extraction/lean/NonosExtraction/TscScaleRefinement.lean`). The rate itself is an atomic the proof reads as a value: nothing here says which rate is loaded.

## The tick

`install_on_bsp` registers the timer handler and programs the boot CPU local APIC timer at 100 Hz, and each other CPU calls `install_on_ap` for its own ([`src/arch/x86_64/interrupt/apic/preemption/install.rs:40-53`](../../src/arch/x86_64/interrupt/apic/preemption/install.rs#L40-L53 "install_on_ap")). A failure on the boot CPU stops the boot with `preemption timer install failed`.

`setup_timer` puts the timer in periodic mode with a divider of 16 and prints `[APIC] Setting up timer at 100 Hz` ([`src/sys/apic/local/timer.rs:32-51`](../../src/sys/apic/local/timer.rs#L32-L51 "setup_timer")). Its count comes from `calibrate_lapic_ticks_per_ms`, which lets the timer run against a 10 ms TSC window ([`src/sys/apic/local_calibrate/calibrate_lapic_ticks_per_ms.rs:30-41`](../../src/sys/apic/local_calibrate/calibrate_lapic_ticks_per_ms.rs#L30-L41 "calibrate_lapic_ticks_per_ms")). The result is clamped between `LAPIC_TICKS_PER_MS_MIN`, 500, and `LAPIC_TICKS_PER_MS_MAX`, 60 000, per millisecond ([`src/sys/apic/local_calibrate/consts.rs:49`](../../src/sys/apic/local_calibrate/consts.rs#L49 "LAPIC_TICKS_PER_MS_MAX")). The TSC rate it trusts comes from `accurate_tsc_hz`: CPUID when it lies between 300 MHz and 6 GHz, else the timer module rate in that band, else 2 GHz ([`src/sys/apic/local_calibrate/accurate_tsc_hz.rs:22-35`](../../src/sys/apic/local_calibrate/accurate_tsc_hz.rs#L22-L35 "accurate_tsc_hz")).

Each tick enters `timer_tick`, which signals end-of-interrupt to the local APIC first, so the timer keeps firing while a switch runs another task ([`src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs:30-43`](../../src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs#L30-L43 "timer_tick")). Then `on_timer_interrupt` runs ([`src/interrupts/timer/tick.rs:21-76`](../../src/interrupts/timer/tick.rs#L21-L76 "on_timer_interrupt")):

1. It records this CPU tick time in its per-CPU block.
2. On the boot CPU only, it advances the machine tick count.
3. It runs the scheduler tick, wakes sleepers whose deadline passed, and finishes deferred wakes.
4. On the boot CPU only, it runs the paced work.
5. If the tick interrupted user mode and a reschedule is due, it switches; see [scheduler and SMP](scheduler-and-smp.md).

The paced work in `paced_work` runs alarms and polls the ACPI power button every 10 ticks, updates the load averages every `LOAD_SAMPLE_TICKS`, 500 ticks, and, in kernels built with `nonos-arch-iommu`, polls the [IOMMU](iommu.md) for faults ([`src/interrupts/timer/clock.rs:32-56`](../../src/interrupts/timer/clock.rs#L32-L56 "LOAD_SAMPLE_TICKS")).

## Keeping the tick alive in idle

An idle CPU halts and waits for the next tick. The idle-timer code records that on parts with C1E an enhanced halt can stop the local APIC timer, and the tick with it. The idle-timer `init` handles this at boot ([`src/arch/x86_64/interrupt/apic/idle_timer/init.rs:26-47`](../../src/arch/x86_64/interrupt/apic/idle_timer/init.rs#L26-L47 "init")):

- If CPUID reports ARAT, the timer runs in every C-state and `hlt` loses no timer interrupt.
- Otherwise, on Intel, it clears the C1E enable bit in `MSR_IA32_POWER_CTL`, `0x1FC` ([`src/arch/x86_64/interrupt/apic/idle_timer/consts.rs:22-23`](../../src/arch/x86_64/interrupt/apic/idle_timer/consts.rs#L22-L23 "MSR_IA32_POWER_CTL")).
- Otherwise `halt_safe` reports false and the idle loop spins instead of halting, which costs power and keeps the tick.

## Wall clock and the time calls

At boot `sys::clock` takes its epoch from the loader UEFI time, else from the timer module RTC reading, else from the RTC directly, through `resolve_epoch_ms` ([`src/sys/clock/core/init.rs:45-51`](../../src/sys/clock/core/init.rs#L45-L51 "resolve_epoch_ms")). `unix_ms` is that epoch plus the elapsed time plus a correction offset ([`src/sys/clock/core/time.rs:51-62`](../../src/sys/clock/core/time.rs#L51-L62 "unix_ms")).

| Call | Number | Returns |
|---|---|---|
| `MkTimeMillis` | `0x534D544D` | the wall clock in Unix milliseconds; -61 until the clock has a rate and an epoch |
| `MkTimeMonotonic` | `0x4E4F4D4D` | milliseconds since boot, never adjusted, so it never goes backwards |
| `MkTimeRtc` | `0x5452544D` | the date and time as year, month, day, hour, minute, second: from the RTC, or from the running clock where the firmware kept the RTC for itself, as edk2 does with the PL031, without the correction of `MkTimeAdjust`; -61 when neither knows a date |
| `MkTimeAdjust` | `0x4441544D` | sets the correction so the wall clock reads `correct_ms`; -22 for a value before 2025-01-01 or after 2100-01-01 |
| `MkCpuTime` | `0x5550434D` | nanoseconds of CPU the caller has run: `which` 0 for the calling thread, 1 for its whole process; -22 for any other `which` |

The numbers are the [syscall tags](../overview/glossary-stark-proof.md#syscall-tag) `SYS_TIME_MILLIS`, `SYS_TIME_MONOTONIC`, `SYS_TIME_RTC` and `SYS_TIME_ADJUST` ([`src/syscall/microkernel/numbers/ipc_process.rs:50-53`](../../src/syscall/microkernel/numbers/ipc_process.rs#L50-L53 "SYS_THREAD_NAME")). The handlers are `sys_time_millis`, `sys_time_monotonic`, `sys_time_rtc` and `sys_time_adjust` ([`src/syscall/microkernel/time/read.rs:46-53`](../../src/syscall/microkernel/time/read.rs#L46-L53 "sys_time_adjust")). The first three need only a valid token. `MkTimeAdjust` needs the `TimeSet` [capability](../overview/glossary-boot-root-record.md#capability), checked by `can_set_time` ([`src/capabilities/token/types/authority_admin.rs:36`](../../src/capabilities/token/types/authority_admin.rs#L36 "can_set_time"), [`abi/syscalls.toml:169-173`](../../abi/syscalls.toml#L169-L173 "MTAD")). The kernel has no network time client of its own; a [capsule](../overview/glossary-boot-root-record.md#capsule) that holds `TimeSet` can correct the clock.

`MkCpuTime` is `SYS_CPU_TIME` ([`src/syscall/microkernel/numbers/ipc_process.rs:61`](../../src/syscall/microkernel/numbers/ipc_process.rs#L61 "SYS_CPU_TIME")), handled by `sys_cpu_time` ([`src/syscall/microkernel/time/cpu_time.rs:25`](../../src/syscall/microkernel/time/cpu_time.rs#L25 "sys_cpu_time")), and needs only a valid token. Each CPU charges the thread it leaves when it switches to another, parks or goes idle, reading the monotonic clock, so the count is exact to the nanosecond and takes no timer tick. A thread that exits leaves its time to the leader of its process, so the total of a process does not fall. The C library answers `clock_gettime` of the CPU-time clocks and of the clocks `clock_getcpuclockid` and `pthread_getcpuclockid` make for the caller itself, `getrusage` and `times` from it; all of the time is reported as user time.

## Present but not used

- The HPET code in `detect_hpet` maps the block the ACPI HPET table names and checks that it answers like one ([`src/arch/x86_64/time/hpet.rs:49-74`](../../src/arch/x86_64/time/hpet.rs#L49-L74 "detect_hpet")). The timer setups that would use it, such as `init_with_hpet` ([`src/arch/x86_64/time/api_init.rs:71-80`](../../src/arch/x86_64/time/api_init.rs#L71-L80 "init_with_hpet")) and the timer module `init` ([`src/arch/x86_64/time/timer/init.rs:37-44`](../../src/arch/x86_64/time/timer/init.rs#L37-L44 "detect_hpet")), are not called on the boot path.
- The local APIC timer runs in periodic mode. `setup_timer` sets `TIMER_MODE_PERIODIC` ([`src/sys/apic/local/timer.rs:49`](../../src/sys/apic/local/timer.rs#L49 "TIMER_MODE_PERIODIC")). The APIC start records whether the CPU has TSC-deadline mode and prints it as `tsc_deadline=`, but no code programs that mode ([`src/arch/x86_64/interrupt/apic/init.rs:60-68`](../../src/arch/x86_64/interrupt/apic/init.rs#L60-L68 "tsc_deadline")).

## Limits

- The tick is fixed at 100 Hz on every CPU, idle or not, but for one case: on aarch64 an idle CPU other than the boot CPU puts its tick off by up to 100 ms (`REST_NS`, [`src/arch/aarch64/timer/preemption/rest.rs:46`](../../src/arch/aarch64/timer/preemption/rest.rs#L46 "REST_NS")), and counts the ticks it slept through as idle time. There is no fully tickless idle.
- Sleep deadlines are checked once per tick, so a sleep can end up to one tick, 10 ms, after its deadline. On aarch64, while the boot CPU has its interrupts masked, the first CPU online after it checks them every two ticks when idle ([`src/arch/aarch64/timer/preemption/rest.rs:81`](../../src/arch/aarch64/timer/preemption/rest.rs#L81 "stands_in")), so a sleep can end up to 20 ms late. With both masked, or no other CPU online, it waits for the rest of another CPU to end, or for the boot CPU.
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
