# SMP long waits and the lock report

This page covers the wait watch for locks that `lock_responsive` does not take and the serial report every long lock wait prints; part of [The kernel](README.md). The rule for `lock_responsive` waits themselves, and what the lines mean, is in [Lock waits that never end](smp-lock-waits.md).

## What it is for

A wait through `lock_responsive` is watched by its own loop ([`src/smp/spin_wait.rs:45-66`](../../src/smp/spin_wait.rs#L45-L66 "wait")). Some locks are waited for by other code: the lock of one address space, a ticket lock drawn in `space_lock.rs`, is waited for in a loop that takes pending interrupts and serves shootdowns between tries ([`src/syscall/microkernel/memory/space_lock.rs:82-98`](../../src/syscall/microkernel/memory/space_lock.rs#L82-L98 "hold")). `LongWait` gives such a loop the same report as a `lock_responsive` wait: once the wait has lasted `REPORT_MS`, it prints where it waits and where the lock was taken ([`src/smp/long_wait.rs:17-22`](../../src/smp/long_wait.rs#L17-L22 "REPORT_MS")).

## API

`long_wait.rs` is generic over a `Watch`, the four things a wait reads and says ([`src/smp/long_wait.rs:30-39`](../../src/smp/long_wait.rs#L30-L39 "Watch")):

| Item | Meaning |
|---|---|
| `now` | the time, in milliseconds |
| `mark` | an address in the frame of the caller, to tell one stack from another |
| `report` | the wait on `lock` at `site` has lasted `ms` |
| `note` | `lock` was taken at `site` |

`LongWait<W>` holds the lock address, the call site, the stack mark, the start time and a `reported` flag ([`src/smp/long_wait.rs:42-49`](../../src/smp/long_wait.rs#L42-L49 "LongWait")). It has three calls:

1. `begin(&lock)` is `#[track_caller]`: it records `Location::caller()`, the mark and `now` ([`src/smp/long_wait.rs:53-63`](../../src/smp/long_wait.rs#L53-L63 "begin")).
2. `again()` after each failed try: when `due` says the wait has lasted `REPORT_MS` and has not been reported, it sets `reported` and calls `report` once ([`src/smp/long_wait.rs:66-72`](../../src/smp/long_wait.rs#L66-L72 "again")).
3. `taken(self)` once the lock is held: it calls `note`, so a later waiter can name this holder ([`src/smp/long_wait.rs:75-77`](../../src/smp/long_wait.rs#L75-L77 "taken")).

`due` is `!reported && now - start >= REPORT_MS`, with a saturating subtraction ([`src/smp/spin_watch.rs:41-43`](../../src/smp/spin_watch.rs#L41-L43 "due")). `REPORT_MS` is 1000 ms ([`src/smp/spin_watch.rs:25`](../../src/smp/spin_watch.rs#L25 "REPORT_MS")). A wait is therefore reported at most once, however long it lasts.

The kernel `Watch` is `Kernel` in `long_wait_kernel.rs`, and `smp::LongWait` is `LongWait<Kernel>` ([`src/smp/long_wait_kernel.rs:27-30`](../../src/smp/long_wait_kernel.rs#L27-L30 "LongWait"), [`src/smp/mod.rs:79`](../../src/smp/mod.rs#L79 "LongWait")). Its four calls are `timestamp_millis`, `stack_mark`, the stuck-spin `report`, and `note` with `shared` false: every `LongWait` take is noted as a writer ([`src/smp/long_wait_kernel.rs:32-48`](../../src/smp/long_wait_kernel.rs#L32-L48 "Kernel")).

## The table of takers

`note` writes the last taker of a lock into one of `SLOTS`, 64, slots chosen by the lock address ([`src/smp/spin_watch.rs:28`](../../src/smp/spin_watch.rs#L28 "SLOTS"), [`src/smp/spin_watch.rs:37`](../../src/smp/spin_watch.rs#L37 "slot_of")). It stores 0 as the lock first, then the site, stack mark and reader flag, all relaxed, and the lock address last with release ([`src/smp/spin_holders.rs:53-60`](../../src/smp/spin_holders.rs#L53-L60 "note")). `taker` reads them back and answers `None` when another lock has used the slot since, or no site was written ([`src/smp/spin_holders.rs:64-72`](../../src/smp/spin_holders.rs#L64-L72 "taker")). Nothing is cleared on release, so the last taker of a lock somebody waits on is its holder.

## The report

`spin_report::report` prints two lines, and a third for a re-take, through `sys::serial::Line` ([`src/smp/spin_report.rs:31-59`](../../src/smp/spin_report.rs#L31-L59 "report")):

1. `[LOCK] cpu=N waiting ms=M pid=P at FILE:LINE`: the CPU, the time waited, the current pid in hex and the site of the wait.
2. `[LOCK] cpu=N held from FILE:LINE`, with `, likely re-taken by its own holder` added for a `Likely` verdict, or `[LOCK] cpu=N holder unknown` when `taker` has nothing.
3. `[FATAL] cpu=N lock re-taken by its own holder, cannot go on`, only for a `ReTaken` verdict.

The CPU number comes from `try_cpu_id`, and an unregistered CPU prints `u64::MAX` ([`src/smp/spin_report.rs:32-35`](../../src/smp/spin_report.rs#L32-L35 "try_cpu_id")). Each line is shorter than the 192-byte serial line and names its CPU, since lines of another CPU may fall between them ([`src/smp/spin_report.rs:25-30`](../../src/smp/spin_report.rs#L25-L30 "192")). The report takes only the serial lock and allocates nothing.

The verdict comes from `judge`, given the frame of the holder, the frame of the waiter, the top of the kernel stack of the waiting CPU and the reader flag ([`src/smp/spin_verdict.rs:43-63`](../../src/smp/spin_verdict.rs#L43-L63 "judge")):

| Verdict | When |
|---|---|
| `ReTaken` | a writer take, the stack top known, and both frames inside the `CHAIN_SPAN` window below it |
| `Other` | a writer take with the waiter inside its known stack and the holder outside it; in any other case, frames `CHAIN_SPAN` or more apart |
| `Likely` | any other case (a reader take, the stack top unknown, or the waiter outside it) with frames less than `CHAIN_SPAN` apart |

`CHAIN_SPAN` is one process kernel stack, 64 KiB, 32 KiB on aarch64 ([`src/smp/spin_watch.rs:32-33`](../../src/smp/spin_watch.rs#L32-L33 "CHAIN_SPAN")). `stack_top` reads `kernel_stack_top` from the per-CPU block and answers 0 when the CPU or block is unknown; only the x86_64 switch path writes that field ([`src/smp/spin_report.rs:74-79`](../../src/smp/spin_report.rs#L74-L79 "stack_top")).

## Order of operations in one wait

1. The waiter draws its ticket and calls `LongWait::begin` ([`src/syscall/microkernel/memory/space_lock.rs:89-90`](../../src/syscall/microkernel/memory/space_lock.rs#L89-L90 "begin")).
2. Each failed try runs `between_tries`, which takes pending interrupts and serves shootdowns, then `again` ([`src/syscall/microkernel/memory/space_lock.rs:96-97`](../../src/syscall/microkernel/memory/space_lock.rs#L96-L97 "again")).
3. At 1000 ms `again` prints the report once; the wait goes on.
4. The take calls `taken`, which writes the table of takers.

The report never ends a wait and never stops the CPU, the `[FATAL]` line included: the CPU keeps trying.

## Tests

`userland/kernel_proofs/src/spin_watch` mounts `long_wait.rs`, `long_wait_kernel.rs`, `spin_holders.rs`, `spin_verdict.rs` and `spin_watch.rs` by `#[path]` ([`userland/kernel_proofs/src/spin_watch/mod.rs:25-42`](../../userland/kernel_proofs/src/spin_watch/mod.rs#L25-L42 "long_wait")). The serial report is replaced there by a stand-in, `spin_report.rs` of the crate, which keeps each report for a test to read ([`userland/kernel_proofs/src/spin_watch/spin_report.rs:17-19`](../../userland/kernel_proofs/src/spin_watch/spin_report.rs#L17-L19 "stand-in")).

- `long_wait_tests.rs` runs `LongWait` over a model clock: quiet until `REPORT_MS`, then one report naming the lock, site and time, never a second, and the take noted at the site of the wait ([`userland/kernel_proofs/src/spin_watch/long_wait_tests.rs:17-21`](../../userland/kernel_proofs/src/spin_watch/long_wait_tests.rs#L17-L21 "REPORT_MS")).
- `long_wait_kernel_tests.rs` runs the kernel watch with the real table of takers: a long wait reaches the report once, a short one is not reported, and both takes are noted as writers ([`userland/kernel_proofs/src/spin_watch/long_wait_kernel_tests.rs:33`](../../userland/kernel_proofs/src/spin_watch/long_wait_kernel_tests.rs#L33 "a_long_wait_reaches_the_report_and_its_take_the_table"), [`userland/kernel_proofs/src/spin_watch/long_wait_kernel_tests.rs:58`](../../userland/kernel_proofs/src/spin_watch/long_wait_kernel_tests.rs#L58 "a_short_wait_is_not_reported_but_its_take_is_noted")).
- `verdict_tests.rs` holds `judge` to the three verdicts.
