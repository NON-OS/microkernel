# ADR 0017: futex and yield as target calls

**Status:** accepted, 2026-12-20. Design only: this record changes no code. It fixes the meaning of `KFTW`, `KFTK` and `KYLD` of the target surface before they land.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

## Context

The target surface keeps a futex and a yield beside the object calls ([`docs/architecture/08-target-syscall-surface-calls.md:86`](../docs/architecture/08-target-syscall-surface-calls.md#L86 "KYLD"), [`:92-93`](../docs/architecture/08-target-syscall-surface-calls.md#L92-L93 "futex_wait")). They name no object but the address space of the caller, so they need no capability; what they need is one timeout convention with the other target calls, and a meaning for `yield_to` before Thread objects exist.

## What the code does today

1. **The futex is keyed on the thread group and the address.** A waiter is queued before the word is read, so a wake that changes the word is never lost ([`src/syscall/microkernel/futex/wait.rs:51`](../src/syscall/microkernel/futex/wait.rs#L51 "join")). The address must be nonzero and 4-byte aligned ([`:35`](../src/syscall/microkernel/futex/wait.rs#L35 "vaddr")).
2. **Its timeout is in milliseconds, and 0 means untimed.** An untimed wait sleeps at most `SAFETY_MS`, a timed one at most `MAX_TIMED_MS`, and the caller rechecks the word after every return ([`src/syscall/microkernel/futex/wait.rs:70`](../src/syscall/microkernel/futex/wait.rs#L70 "SAFETY_MS"), [`src/syscall/microkernel/futex/queue.rs:23-25`](../src/syscall/microkernel/futex/queue.rs#L23-L25 "MAX_TIMED_MS")).
3. **Wake returns the number woken, and a count of 0 wakes all** ([`src/syscall/microkernel/futex/wake.rs:30`](../src/syscall/microkernel/futex/wake.rs#L30 "sys_futex_wake")).
4. **Yield names nobody** ([`src/syscall/microkernel/process.rs:58`](../src/syscall/microkernel/process.rs#L58 "sys_yield")).
5. **The landed target calls share a timeout convention.** A timeout in nanoseconds: 0 does not wait, `u64::MAX` waits until the call ends, any other value is rounded up to whole milliseconds ([`src/syscall/microkernel/capability/message.rs:105-113`](../src/syscall/microkernel/capability/message.rs#L105-L113 "deadline")).

## Decision (proposed)

1. **`KFTW(addr, expected, timeout_ns)`** runs the futex of today on the same key, with the timeout of the target calls: 0 compares the word and returns at once without sleeping, `u64::MAX` waits untimed, any other value is rounded up to milliseconds and kept under `MAX_TIMED_MS`. Every return that is not an error is 0, a spurious one included, so the caller rechecks the word as today. EINVAL for an address that is 0 or not 4-byte aligned, EFAULT for one it cannot read.
2. **`KFTK(addr, n)`** wakes up to `n` live waiters on the key of the caller and returns how many woke. `n` is a u32; 0 wakes none, unlike the old call, so every call of the target surface counts what it asks for. `u32::MAX` wakes all.
3. **`KYLD(t)`** with `t` 0 yields as today. Any other handle is EBADF until Thread objects land, and then names a thread of the table of the caller to run next; the record of the thread family settles that second form.
4. **Shared code, new numbers.** The handlers call the futex and yield of today; the old `MFTW`, `MFTK` and `MYLD` keep running beside them until no capsule uses them, then retire through `src/syscall/microkernel/retired.rs`.

## Why

One timeout convention across the target surface lets a C library and a std port pass one value to every blocking call. A wake count of 0 that wakes nobody keeps the ABI free of a magic value, as `u32::MAX` already names every waiter. Reusing the futex of today keeps its queue-before-read order, which closes the lost-wake race, instead of proving a second one.

## Alternatives

- **Keep milliseconds and 0 as untimed.** Rejected: it makes the futex the one target call whose 0 means wait.
- **A futex as a capability object.** Rejected for now: the key is already the address space of the caller, and an object would add a slot per lock for no authority gained.

## Limits

The futex stays private to a thread group: a futex shared between processes needs a shared MemoryObject (ADR 0009) and a key on the object, which comes after the memory family lands. A new call reaches files beyond the capability lane: the ABI table, the number registries, the formal syscall list, the C library and the generated ABI pages.

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0017-futex-and-yield.md
python3 tools/doc_style/doc_style.py adr/0017-futex-and-yield.md
```
