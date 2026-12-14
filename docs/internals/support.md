# Sys, time and log

Three support modules the rest of the kernel leans on. `src/sys/` is the platform-near glue: APIC and early IDT on x86_64, port I/O, the timer, the wall clock, serial, the boot-log screen, diagnostics, bench marks and the `IrqMutex`. `src/time/` is monotonic elapsed time from the CPU counter. `src/log/` is the hash-chained kernel log with its `log_*` macros. The guarantees: `time::now_ns` never runs backwards, and every log entry is chained by SHA3-256 to the one before it ([`src/log/manager/state.rs:69-73`](../../src/log/manager/state.rs#L69-L73 "last_hash")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    counter["arch counter<br/>TSC or CNTPCT_EL0"]:::ring0
    rtc["arch::wall_clock<br/>RTC"]:::ring0
    handoff["loader handoff<br/>tsc_hz, epoch"]:::trusted
    time["time::now_ns<br/>monotonic"]:::ring0
    clock["sys::clock::unix_ms<br/>wall time"]:::ring0
    log["LogManager<br/>SHA3 chain"]:::ring0
    ram["RAM ring<br/>1,024 entries"]:::ring0
    serial["serial backend<br/>test images only"]:::ring0
    counter -->|ticks since anchor| time
    handoff -->|epoch, rate| clock
    rtc -->|epoch if handoff is 0| clock
    counter -->|TSC elapsed| clock
    log -->|every entry| ram
    log -->|Warn and worse| serial
    time -->|timestamp_millis| log
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## time

`time` is elapsed time, not a date ([`src/time/mod.rs:27-28`](../../src/time/mod.rs#L27-L28 "wall_clock")). `anchor` latches the counter rate and reading once; `ticks_since_anchor` is a saturating subtraction, so a counter that seems to run backwards reads as no time passed ([`src/time/boot.rs:35-45`](../../src/time/boot.rs#L35-L45 "saturating_sub")). `now_ns` scales in 128-bit arithmetic so the product cannot overflow, and assumes 2.5 GHz on x86_64 when no rate was reported ([`src/time/now.rs:29-48`](../../src/time/now.rs#L29-L48 "ASSUMED_HZ")).

| Item | Where | What it does |
|---|---|---|
| `now_ns` | [`src/time/now.rs:37`](../../src/time/now.rs#L37 "now_ns") | Nanoseconds since the anchor. |
| `timestamp_millis` / `timestamp_secs` | [`src/time/units.rs:26`](../../src/time/units.rs#L26 "timestamp_millis") / [`:32`](../../src/time/units.rs#L32 "timestamp_secs") | Elapsed milliseconds and seconds. |
| `monotonic_ns` / `current_ticks` | [`src/time/units.rs:46`](../../src/time/units.rs#L46 "monotonic_ns") / [`:38`](../../src/time/units.rs#L38 "current_ticks") | Monotonic nanoseconds; raw ticks. |
| `anchor` | [`src/time/boot.rs:35`](../../src/time/boot.rs#L35 "anchor") | Latch rate and counter; `late_rate` measures a TSC rate against the ACPI PM timer when it was unknown. |

## sys

The wall clock is not read from the RTC on each call. `sys::clock::init` records the TSC rate and the boot epoch from the handoff, falling back to calibration and to an RTC read when either is zero ([`src/sys/clock/core/init.rs:26-50`](../../src/sys/clock/core/init.rs#L26-L50 "resolve_epoch_ms")); `unix_ms` is that epoch plus TSC time since boot plus the NTP offset ([`src/sys/clock/core/time.rs:51-58`](../../src/sys/clock/core/time.rs#L51-L58 "unix_ms")).

| Item | Where | What it does |
|---|---|---|
| `unix_ms` | [`src/sys/clock/core/time.rs:51`](../../src/sys/clock/core/time.rs#L51 "unix_ms") | Wall time in milliseconds. |
| `struct Time` / `get_time` | [`src/sys/clock/time.rs:23`](../../src/sys/clock/time.rs#L23 "Time") / [`:29`](../../src/sys/clock/time.rs#L29 "get_time") | Local hour, minute and second with the timezone policy offset. |
| `struct IrqMutex` | [`src/sys/sync/irq_mutex/state.rs:26`](../../src/sys/sync/irq_mutex/state.rs#L26 "IrqMutex") | A spin lock that masks local interrupts; the guard restores them. |
| `register_callback` | [`src/sys/timer/callback.rs:33`](../../src/sys/timer/callback.rs#L33 "register_callback") | A periodic callback; at most 16, `None` past that. |
| `struct Site` / `refused` | [`src/sys/diag/mod.rs:38`](../../src/sys/diag/mod.rs#L38 "Site") / [`:66`](../../src/sys/diag/mod.rs#L66 "refused") | A refusal line per gate: the first 64 print, then one in 512. |
| `io_wait` | [`src/sys/io/ops.rs:76`](../../src/sys/io/ops.rs#L76 "io_wait") | The port-I/O settle wait beside `inb` and `outb`. |
| `idt_setup` | [`src/sys/mod.rs:40`](../../src/sys/mod.rs#L40 "idt_setup") | The early IDT setup, x86_64 only. |

## log

`LOGGER` is an `IrqMutex<Option<LogManager>>`, built in place ([`src/log/manager/state.rs:31`](../../src/log/manager/state.rs#L31 "LOGGER")). Each entry is stamped with the counter and CPU, hashed with the previous hash, sent to the backends when it is `Warn` or worse, and always written to the RAM ring:

[`src/log/manager/state.rs:80-86`](../../src/log/manager/state.rs#L80-L86 "ram_buffer")
```rust
        if (sev as u8) >= (Severity::Warn as u8) {
            for backend in self.backends.iter_mut() {
                backend.write(&entry);
            }
        }

        self.ram_buffer.write(&entry);
```

There is no screen backend. `init` adds the serial backend only on the attack-suite and serial-debug images ([`src/log/manager/lifecycle.rs:28-33`](../../src/log/manager/lifecycle.rs#L28-L33 "SerialBackend")), and that backend budgets the echo per tag ([`src/log/backend/serial.rs:17-26`](../../src/log/backend/serial.rs#L17-L26 "budgeted")). The shutdown wipe never waits for the lock: a log held at that moment keeps its text ([`src/log/manager/lifecycle.rs:35-48`](../../src/log/manager/lifecycle.rs#L35-L48 "try_lock")).

| Item | Where | What it does |
|---|---|---|
| `init` / `wipe_ram_log` | [`src/log/manager/lifecycle.rs:28`](../../src/log/manager/lifecycle.rs#L28 "init") / [`:38`](../../src/log/manager/lifecycle.rs#L38 "wipe_ram_log") | Start the backends once; overwrite the RAM log. |
| `log` / `log_critical` | [`src/log/manager/api.rs:26`](../../src/log/manager/api.rs#L26 "log") / [`:36`](../../src/log/manager/api.rs#L36 "log_critical") | Record an entry; the panic-path entry. |
| `get_log_entries` / `get_recent_logs` | [`src/log/manager/api.rs:44`](../../src/log/manager/api.rs#L44 "get_log_entries") / [`:52`](../../src/log/manager/api.rs#L52 "get_recent_logs") | Read the ring back. |
| `RAM_BUF_SIZE` | [`src/log/backend/ram_buffer.rs:20`](../../src/log/backend/ram_buffer.rs#L20 "RAM_BUF_SIZE") | 1,024 entries; the oldest is overwritten. |
| `enum Severity` | [`src/log/types/severity.rs:18`](../../src/log/types/severity.rs#L18 "Severity") | `Debug`, `Info`, `Warn`, `Err`, `Fatal`. |
| the macros | [`src/log/macros.rs:22`](../../src/log/macros.rs#L22 "info") | `info!`, `warn!`, `error!`, `debug!`, `log_*!`, `security_log!`. |

`dbg_ring`, a binary trace ring, is compiled only with the `dbg-ring` feature ([`src/log/mod.rs:23-25`](../../src/log/mod.rs#L23-L25 "dbg-ring")).

## Limits

- `sys::clock::unix_timestamp` is uptime plus a fixed 2024-01-01 epoch, not the wall clock; use `unix_ms` for a date ([`src/sys/clock/mod.rs:36-38`](../../src/sys/clock/mod.rs#L36-L38 "unix_timestamp")).
- Without a reported rate, x86_64 time runs at the assumed 2.5 GHz and so at the wrong speed ([`src/time/now.rs:21-29`](../../src/time/now.rs#L21-L29 "ASSUMED_HZ")).
- O-N5 (time synchronised without clear NTP, error under 1 second after an hour) is open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml log_
cargo test --manifest-path userland/kernel_proofs/Cargo.toml rtc_time
```

See also [Logging](../kernel/logging.md), [Timers](../kernel/timers.md), [interrupts](interrupts.md) and [arch](arch.md).
