// NONOS Operating System (AGPL-3.0-or-later)
//! What the aarch64 entries count, read from the source of the kernel: the
//! ticks of the machine, system calls, interrupts and faults, the totals a
//! task manager shows.

use crate::source::{code, order};

/// A share of the processor is ticks over the ticks of the machine: with
/// the second standing at zero every process reads zero.
#[test]
fn the_boot_cpu_advances_the_clock_of_the_machine_before_it_charges_the_tick() {
    let handler = code("arch/aarch64/timer/preemption/handler.rs");
    order(
        &handler,
        &[
            "fn timer_tick(",
            "cpu_id() == 0;",
            "if counts {",
            "clock::advance();",
            "}",
            "tick();",
            "if !counts {",
            "return;",
            "clock::paced_work();",
        ],
    );
    let clock = code("interrupts/timer/clock.rs");
    order(&clock, &["fn advance() {", "state::increment_ticks();"]);
    order(&clock, &["fn paced_work() {", "update_load_averages();"]);
}

#[test]
fn a_system_call_is_counted_before_it_is_served() {
    let svc = code("arch/aarch64/exceptions/handlers/svc.rs");
    order(
        &svc,
        &[
            "foreign::seal::native(frame.x8)",
            "Some(sc) =>",
            "count_syscall();",
            "contract_dispatch(sc",
        ],
    );
    assert_eq!(svc.matches("contract_dispatch(").count(), 1, "a call served past the count");
    let door = code("syscall/entry.rs");
    order(
        &door,
        &[
            "pub fn handle_syscall(",
            "count_syscall();",
            "pub fn count_syscall(",
            "Kind::Syscall",
            "Total::Syscalls",
        ],
    );
}

#[test]
fn every_interrupt_taken_and_every_abort_of_a_program_is_counted_once() {
    let irq = code("arch/aarch64/exceptions/handlers/irq.rs");
    order(&irq, &["fn serve(", "Total::Interrupts", "lines::serve(taken.line)"]);
    assert_eq!(irq.matches("Total::Interrupts").count(), 1);
    let sync = code("arch/aarch64/exceptions/handlers/sync.rs");
    order(
        &sync,
        &[
            "const EC_ABORT_LOWER: [u8; 2] = [0x20, 0x24];",
            "fn serve_lower(",
            "if EC_ABORT_LOWER.contains(&ec) {",
            "accounting::Kind::Fault",
            "accounting::Total::Faults",
            "deliver(frame)",
        ],
    );
}
