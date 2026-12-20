# ADR 0018: one-shot timers onto notifications

**Status:** accepted, 2026-12-20. Design only: this record changes no code. It fixes the meaning of `KTMR` of the target surface before it lands.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

## Context

The target surface gives time as a read-only clock page and a one-shot timer that signals a notification ([`docs/architecture/08-target-syscall-surface-calls.md:114`](../docs/architecture/08-target-syscall-surface-calls.md#L114 "timer_arm"), [`:120`](../docs/architecture/08-target-syscall-surface-calls.md#L120 "clock page")). A service that waits on one notification for its interrupts, its messages and its deadlines then needs no thread per timeout. This record fixes who may arm a timer, what it signals, how many a process holds, and where it fires.

## What the code does today

1. **A signal ORs bits into a notification word** and lists the threads to wake ([`src/capabilities/core/ipc/notify.rs:71`](../src/capabilities/core/ipc/notify.rs#L71 "signal"), [`src/capabilities/core/notice.rs:39`](../src/capabilities/core/notice.rs#L39 "signal")), all under one lock, with the wakes after it ([`src/capabilities/held.rs:105-110`](../src/capabilities/held.rs#L105-L110 "HELD")).
2. **The kernel keeps no timer list for user code.** Its timer interrupt advances the clock and wakes sleepers past their deadline ([`src/interrupts/timer/tick.rs:21`](../src/interrupts/timer/tick.rs#L21 "on_timer_interrupt"), [`:103`](../src/interrupts/timer/tick.rs#L103 "wake_due")).
3. **The clock is in nanoseconds** ([`src/time/now.rs:37`](../src/time/now.rs#L37 "now_ns")), and the landed target calls take their timeouts in nanoseconds ([`src/syscall/microkernel/capability/message.rs:105-107`](../src/syscall/microkernel/capability/message.rs#L105-L107 "deadline")).

## Decision (proposed)

1. **`KTMR(n, bit, deadline_ns)`** arms a one-shot timer: at the first tick at or after `deadline_ns` on the clock of `now_ns`, bit `bit` is ORed into the notification `n` names, and its waiters wake, as a signal does. It needs the `Signal` right on `n`. `bit` 64 or more is EINVAL. A deadline already past fires at the next tick.
2. **A timer is named by its notification and bit.** Arming the same pair again moves its deadline; `deadline_ns` 0 disarms it. There is no handle for a timer, so no slot and no object.
3. **Timers live in the capability core**, by process: a row holds the notification id with its generation, the bit and the deadline. At most `TIMERS` (proposed 16) a process; one more is EAGAIN, the answer of a spent quota today.
4. **A timer never outlives what it names.** Its row goes when the process that armed it closes, and a row whose notification id no longer matches the generation of its index is dropped at firing, never signalled into a newer object at that index.
5. **Firing takes the core lock only if it is free.** The tick runs with interrupts closed on a CPU that may hold the lock in a system call, so it tries the lock once; when the lock is taken, the due rows wait for the next tick, at most one tick late. The wakes run after the lock, as for a signal.
6. **A timer carries no badge.** A signal ORs the badge of the capability; a timer ORs `1 << bit` alone, so the waiter tells a deadline from a message by the bit it chose.

## Why

Naming a timer by its notification and bit keeps the target surface at one call and adds no object kind to prove. Keeping rows in the core lets the same host tests and extraction hold them as hold signals. A try of the lock is the only safe choice from an interrupt; a spin on a lock the interrupted code holds never ends.

## Alternatives

- **A Timer object kind.** Rejected: a handle per timer adds a slot, a derivation and a revoke path for authority the notification already carries.
- **Fire from a kernel thread.** Rejected for now: it adds a thread and a wake per deadline to save at most one tick of lateness.

## Limits

The granularity is the tick, about 10 ms on the periodic timers of aarch64 and riscv64 ([`src/interrupts/timer/tick.rs:100-107`](../src/interrupts/timer/tick.rs#L100-L107 "10 ms")). `KTAD`, which moves the clock, is the time-setting class and a record of its own. The call reaches files beyond the capability lane, as each new call does (ADR 0017, Limits).

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0018-timers-onto-notifications.md
python3 tools/doc_style/doc_style.py adr/0018-timers-onto-notifications.md
```
