# SMP boot budget and the ticket lock guard

Two small files in `src/smp` that host proofs mount by path. `boot_budget.rs` turns a deadline in milliseconds into time counter ticks for the boot CPU, with a fallback when the counter rate is unknown. `ticket_guard.rs` is what holding a `TicketMutex` gives: access to its data while the guard lives, and the next number served when it drops, so each number is served once. Part of [Scheduler and SMP](scheduler-and-smp.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    taker[CPU taking the lock] -->|draw| lock[TicketMutex]
    lock -->|served or try_lock| guard[TicketGuard]
    guard -->|deref| data[protected data]
    guard -->|drop, serve_next| lock
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    class taker,lock,guard,data ring0
```

## The boot budget

`budget_ticks(ms, hz, fallback)` is a `const fn`; it gives `fallback` when the rate is zero or too low to express one millisecond ([`src/smp/boot_budget.rs:19-20`](../../src/smp/boot_budget.rs#L19-L20 "fallback")):

[`src/smp/boot_budget.rs:21-28`](../../src/smp/boot_budget.rs#L21-L28 "budget_ticks")
```rust
pub const fn budget_ticks(ms: u64, hz: u64, fallback: u64) -> u64 {
    let ticks = (hz / 1000).saturating_mul(ms);
    if ticks == 0 {
        fallback
    } else {
        ticks
    }
}
```

The multiplication saturates, so a large rate or deadline cannot wrap to a short wait. Its one caller is `wait_for` in the AP bring-up, which spins on a condition until the budget runs out and then reads the condition once more ([`src/smp/init/ap_unit/wait.rs:43-54`](../../src/smp/init/ap_unit/wait.rs#L43-L54 "wait_for")). The rate is the TSC frequency, and the fallback is 5,000,000,000 ticks, about a second at up to 5 GHz ([`src/smp/init/ap_unit/wait.rs:40-41`](../../src/smp/init/ap_unit/wait.rs#L40-L41 "GHz")).

| Deadline | Value | Source |
|---|---|---|
| AP entry | 1000 ms | [`src/smp/init/ap_unit/wait.rs:33`](../../src/smp/init/ap_unit/wait.rs#L33 "AP_ENTRY_TIMEOUT_MS") |
| AP online | 1000 ms | [`src/smp/init/ap_unit/wait.rs:34`](../../src/smp/init/ap_unit/wait.rs#L34 "AP_ONLINE_TIMEOUT_MS") |
| AP park answer | 100 ms | [`src/smp/init/ap_unit/wait.rs:39`](../../src/smp/init/ap_unit/wait.rs#L39 "AP_PARK_TIMEOUT_MS") |

The `smp_bringup` group of `kernel_proofs` mounts the file by path ([`userland/kernel_proofs/src/smp_bringup/mod.rs:31`](../../userland/kernel_proofs/src/smp_bringup/mod.rs#L31 "boot_budget")).

## The ticket guard

`TicketMutex` holds a `next` counter, a `serving` counter and the data ([`src/smp/ticket.rs:32-36`](../../src/smp/ticket.rs#L32-L36 "TicketMutex")). Only `TicketMutex` makes a guard: `new` is `pub(super)` ([`src/smp/ticket_guard.rs:28-32`](../../src/smp/ticket_guard.rs#L28-L32 "TicketGuard")), called from `served` once the number drawn is being served, from `try_lock` when nobody holds or waits, and from `take_over` ([`src/smp/ticket.rs:56-71`](../../src/smp/ticket.rs#L56-L71 "served"), [`src/smp/ticket.rs:84-88`](../../src/smp/ticket.rs#L84-L88 "take_over")).

- `Deref` and `DerefMut` give the data, relying on the guard being the one hold the number allows ([`src/smp/ticket_guard.rs:39-53`](../../src/smp/ticket_guard.rs#L39-L53 "Deref")).
- `Drop` calls `serve_next`; only the holder moves the count, so each number is served once ([`src/smp/ticket_guard.rs:55-60`](../../src/smp/ticket_guard.rs#L55-L60 "TicketGuard")). `serve_next` adds one to `serving` with Release ordering, which hands the next holder what this one wrote ([`src/smp/ticket.rs:94-97`](../../src/smp/ticket.rs#L94-L97 "hold")).

`src/smp` exports both types ([`src/smp/mod.rs:82`](../../src/smp/mod.rs#L82 "TicketGuard")). The responsive lock returns a `TicketGuard` ([`src/smp/responsive_lock.rs:55`](../../src/smp/responsive_lock.rs#L55 "TicketGuard")), the address-space lock of the memory calls keeps one ([`src/syscall/microkernel/memory/space_lock.rs:56`](../../src/syscall/microkernel/memory/space_lock.rs#L56 "TicketGuard")), and the guest peer lock names it `Held` ([`src/process/foreign/peer_lock.rs:29`](../../src/process/foreign/peer_lock.rs#L29 "TicketGuard")). The `ticket_lock` group of `kernel_proofs` mounts the guard by path ([`userland/kernel_proofs/src/ticket_lock/mod.rs:31`](../../userland/kernel_proofs/src/ticket_lock/mod.rs#L31 "ticket_guard")).

## Limits

- `take_over` passes over every number drawn before it, and is only sound once every other CPU has halted for good, at the power-off wipe ([`src/smp/ticket.rs:73-83`](../../src/smp/ticket.rs#L73-L83 "lock")).
- `budget_ticks` counts whole kHz: a rate below 1000 Hz gives the fallback ([`src/smp/boot_budget.rs:22`](../../src/smp/boot_budget.rs#L22 "saturating_mul")).

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml ticket_lock
cargo test --manifest-path userland/kernel_proofs/Cargo.toml smp_bringup
grep -rn "TicketGuard" src --include=*.rs
```
