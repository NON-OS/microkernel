# SMP boot claim and AP parking

This page covers the one word an AP and the boot CPU decide each start on, the race for it, and the park of an AP that missed its online deadline; part of [The kernel](README.md), with the full bring-up order in [Scheduler and SMP: CPUs and per-CPU state](scheduler-and-smp-cpus.md#starting-the-other-cpus).

## Why one word decides

The real-mode trampoline holds one boot context, and the boot CPU rewrites it for each AP in turn. An AP that is woken but slow would read whatever the context holds when it gets there; if the boot CPU has moved on, that is the stack and CPU number of the next AP, and two CPUs would run on one stack ([`src/smp/boot_race.rs:18-21`](../../src/smp/boot_race.rs#L18-L21 "trampoline")). So the AP and the boot CPU race for one word in the descriptor of the AP, `boot_claim`, and exactly one wins ([`src/smp/types.rs:105-107`](../../src/smp/types.rs#L105-L107 "boot_claim")).

## The word

`BootClaim` wraps one `AtomicU32` ([`src/smp/boot_claim.rs:31`](../../src/smp/boot_claim.rs#L31 "BootClaim")) with five values:

| Value | Name | Meaning |
|---|---|---|
| 0 | `WAITING` | armed, the AP has not claimed ([`src/smp/boot_claim.rs:25`](../../src/smp/boot_claim.rs#L25 "WAITING")) |
| 1 | `ENTERED` | the AP claimed its start and runs |
| 2 | `ABANDONED` | the boot CPU gave up first |
| 3 | `PARK_ASKED` | the boot CPU asked an entered AP to park |
| 4 | `PARKED` | the AP parked: halted, interrupts masked, no lock held ([`src/smp/boot_claim.rs:29`](../../src/smp/boot_claim.rs#L29 "PARKED")) |

`arm` stores `WAITING` with release; only the boot CPU calls it, for a slot it has never handed out ([`src/smp/boot_claim.rs:40-42`](../../src/smp/boot_claim.rs#L40-L42 "arm")). `configure_descriptor` arms it after it writes the identity and stack, before the descriptor leaves `Offline` ([`src/smp/init/ap_unit/prepare.rs:32-34`](../../src/smp/init/ap_unit/prepare.rs#L32-L34 "arm")). `entered` reads true for `ENTERED`, `PARK_ASKED` and `PARKED`: the AP claimed, whatever has been asked of it since ([`src/smp/boot_claim.rs:45-47`](../../src/smp/boot_claim.rs#L45-L47 "entered")).

## Every move is a compare-exchange

| Call | From | To | Caller |
|---|---|---|---|
| `ap_enter` | `WAITING` | `ENTERED` | the AP, first thing in Rust ([`src/smp/boot_race.rs:43-45`](../../src/smp/boot_race.rs#L43-L45 "ap_enter")) |
| `bsp_abandon` | `WAITING` | `ABANDONED` | the boot CPU, when its wait expires ([`src/smp/boot_race.rs:49-51`](../../src/smp/boot_race.rs#L49-L51 "bsp_abandon")) |
| `ask_park` | `ENTERED` | `PARK_ASKED` | the boot CPU, past the online deadline ([`src/smp/boot_park.rs:36-38`](../../src/smp/boot_park.rs#L36-L38 "ask_park")) |
| `ap_park` | `PARK_ASKED` | `PARKED` | the AP, at a checkpoint ([`src/smp/boot_park.rs:47-49`](../../src/smp/boot_park.rs#L47-L49 "ap_park")) |

Each uses `AcqRel` on success and `Acquire` on failure, and reports whether it moved the word. `park_asked` and `parked` are plain acquire loads ([`src/smp/boot_park.rs:41-55`](../../src/smp/boot_park.rs#L41-L55 "park_asked")). Since every move starts from one fixed value, `ap_enter` and `bsp_abandon` cannot both succeed, and `ask_park` succeeds at most once per start.

## The order for one AP

`start` runs on the boot CPU for each AP ([`src/smp/init/ap_unit.rs:37`](../../src/smp/init/ap_unit.rs#L37 "start")):

1. Map the stack, fill the descriptor, arm the claim, write the trampoline context, then a `SeqCst` fence so `Starting` is visible before INIT can land ([`src/smp/init/ap_unit.rs:55`](../../src/smp/init/ap_unit.rs#L55 "fence")).
2. Send INIT and two STARTUP. If the send fails, `abandon` is tried at once, since a STARTUP may or may not have reached the AP ([`src/smp/init/ap_unit.rs:62`](../../src/smp/init/ap_unit.rs#L62 "abandon")).
3. Wait `AP_ENTRY_TIMEOUT_MS`, 1000 ms, for `entered` ([`src/smp/init/ap_unit/wait.rs:33`](../../src/smp/init/ap_unit/wait.rs#L33 "AP_ENTRY_TIMEOUT_MS")). On a timeout `abandon` takes the word; if it wins, the AP is `no response, parked` ([`src/smp/init/ap_unit.rs:68`](../../src/smp/init/ap_unit.rs#L68 "abandon")).
4. Wait `AP_ONLINE_TIMEOUT_MS`, 1000 ms, for `Online` ([`src/smp/init/ap_unit/wait.rs:34`](../../src/smp/init/ap_unit/wait.rs#L34 "AP_ONLINE_TIMEOUT_MS"), [`src/smp/init/ap_unit.rs:73`](../../src/smp/init/ap_unit.rs#L73 "AP_ONLINE_TIMEOUT_MS")).
5. Past that deadline, `park` ([`src/smp/init/ap_unit.rs:78`](../../src/smp/init/ap_unit.rs#L78 "park")).

On the AP, `ap_entry` calls `ap_enter` before anything else. When it loses, the AP masks interrupts and halts in a loop, touching no lock and no shared structure ([`src/smp/ap/entry.rs:41-46`](../../src/smp/ap/entry.rs#L41-L46 "ap_enter")). An AP that won has finished with the context, so the boot CPU may reuse it at once, even if that AP is slow to reach `Online` ([`src/smp/boot_race.rs:28-29`](../../src/smp/boot_race.rs#L28-L29 "reused")).

### Abandon

`abandon` returns false when `bsp_abandon` loses: the AP entered and runs, and is waited for instead. When it wins, the descriptor goes back to `Offline` and `reset` sends INIT, which holds the core in wait-for-SIPI with an empty TLB ([`src/smp/init/ap_unit/abandon.rs:23-37`](../../src/smp/init/ap_unit/abandon.rs#L23-L37 "abandon")).

### Park

An AP that entered runs kernel code on the kernel tables, so INIT may not land inside one of its steps: a step can hold the paging manager or allocator lock, and every later taker would spin ([`src/smp/boot_park.rs:19-25`](../../src/smp/boot_park.rs#L19-L25 "INIT")). `park` works in three moves ([`src/smp/init/ap_unit/park.rs:37-66`](../../src/smp/init/ap_unit/park.rs#L37-L66 "park")):

1. `ask_park`. If it fails, the claim was not entered, the line `stuck at bring-up` is printed, and the AP stays a shootdown target.
2. Wait `AP_PARK_TIMEOUT_MS`, 100 ms, for `parked` or `Online` ([`src/smp/init/ap_unit/wait.rs:39`](../../src/smp/init/ap_unit/wait.rs#L39 "AP_PARK_TIMEOUT_MS")). An AP that passed its last checkpoint before the request goes `Online` and is reported `online, late`.
3. Only when `parked` reads true does `reset` send INIT; on success the descriptor goes to `Offline` ([`src/smp/init/ap_unit/park.rs:55-58`](../../src/smp/init/ap_unit/park.rs#L55-L58 "Offline")).

The AP side is `checkpoint`: it returns unless `park_asked` reads true, then calls `ap_park` and halts with interrupts masked, forever ([`src/smp/ap/park.rs:30-41`](../../src/smp/ap/park.rs#L30-L41 "checkpoint")). `bring_up` calls `checkpoint` after each of its steps ([`src/smp/ap/bring_up.rs:33`](../../src/smp/ap/bring_up.rs#L33 "checkpoint")), and `scripts/check_ap_checkpoints.py` holds `bring_up` to that shape: no guard lives across its statements, and every step is followed by a checkpoint.

## Failure behaviour

| Case | State left | Line printed |
|---|---|---|
| AP never entered, abandon won | `Offline` | `no response, parked` |
| AP entered, missed `Online`, parked, INIT sent | `Offline` | `abandoned at bring-up: missed its online deadline; parked and reset by INIT` |
| AP did not park within 100 ms | `Starting` | `it did not park within 100 ms; it stays a shootdown target` ([`src/smp/init/ap_unit/park.rs:50-52`](../../src/smp/init/ap_unit/park.rs#L50-L52 "parked")) |
| AP parked, INIT failed | `Starting` | `parked, INIT failed` and the reason |

A CPU left `Starting` stays a target of every kernel shootdown, so the deadline of the next one stops the machine instead of leaving stale entries ([`src/memory/paging/manager/shootdown/eligible.rs:40-42`](../../src/memory/paging/manager/shootdown/eligible.rs#L40-L42 "may_hold_entries")).

## Tests

`userland/kernel_proofs/src/smp_bringup` mounts `boot_claim.rs`, `boot_park.rs` and `boot_race.rs` by `#[path]`; all three use nothing but `core` ([`userland/kernel_proofs/src/smp_bringup/mod.rs:33-38`](../../userland/kernel_proofs/src/smp_bringup/mod.rs#L33-L38 "boot_claim")). `claim_tests.rs` holds the start race: one winner between `ap_enter` and `bsp_abandon`, including with the AP on its own thread ([`userland/kernel_proofs/src/smp_bringup/claim_tests.rs:25`](../../userland/kernel_proofs/src/smp_bringup/claim_tests.rs#L25 "claim_has_one_winner"), [`userland/kernel_proofs/src/smp_bringup/claim_tests.rs:40`](../../userland/kernel_proofs/src/smp_bringup/claim_tests.rs#L40 "claim_race_never_has_two_winners")). `park_tests.rs` holds the park: only an entered AP is asked, only once, and the race between the request and the AP has one answer ([`userland/kernel_proofs/src/smp_bringup/park_tests.rs:21`](../../userland/kernel_proofs/src/smp_bringup/park_tests.rs#L21 "only_an_entered_ap_is_asked_to_park_and_only_once"), [`userland/kernel_proofs/src/smp_bringup/park_tests.rs:44`](../../userland/kernel_proofs/src/smp_bringup/park_tests.rs#L44 "the_park_race_has_one_answer")).
