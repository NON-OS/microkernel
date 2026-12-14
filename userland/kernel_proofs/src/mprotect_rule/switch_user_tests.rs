// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A tick switches away only when it interrupted user mode, on x86_64,
//! aarch64 and riscv64: kernel code holds plain spin locks with interrupts
//! open, and a switch inside one hands the CPU to a task that spins on it.
//! The lock of an address space leans on this: a caller keeps its CPU from
//! its claim to its release, so a slot per CPU is free (space_lock.rs).

use std::path::Path;

const TICK: &str = include_str!("../../../../src/interrupts/timer/tick.rs");
const TRAMPOLINE: &str = include_str!("../../../../src/interrupts/isr/timer_trampoline/handler.rs");
const IDT: &str = include_str!("../../../../src/interrupts/idt/table_irqs.rs");
const LAPIC: &str =
    include_str!("../../../../src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs");
const EL0: &str = include_str!("../../../../src/arch/aarch64/exceptions/handlers/el0_return.rs");
const IRQ: &str = include_str!("../../../../src/arch/aarch64/exceptions/handlers/irq.rs");
const ARM_TICK: &str = include_str!("../../../../src/arch/aarch64/timer/preemption/handler.rs");
const RV_TICK: &str = include_str!("../../../../src/arch/riscv64/timer/interrupt.rs");
const RV_IRQ: &str = include_str!("../../../../src/arch/riscv64/interrupts/handlers/interrupt.rs");
const SCHED_TICK: &str = include_str!("../../../../src/process/scheduler/preemption/tick.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

fn preempts(src: &str) -> bool {
    src.contains("SwitchIntent::Preempt") || src.contains("switch(")
}

#[test]
fn x86_64_switches_at_a_tick_only_from_user_mode() {
    let body = &TICK[at(TICK, "fn switch_if_due()")..at(TICK, "pub fn tick()")];
    let origin =
        at(body, "let from_user =\n        crate::smp::percpu::current().tick_from_user.load(");
    let guard = at(body, "if from_user\n        && crate::smp::preempt_enabled()");
    assert!(origin < guard && guard < at(body, "contract::switch("));
    assert_eq!(TICK.matches("contract::switch(").count(), 1, "one switch, in switch_if_due");
    let set = at(TRAMPOLINE, "crate::process::accounting::set_tick_origin(from_user);");
    assert!(set < at(TRAMPOLINE, "timer::on_timer_fire();"), "the origin is set before the tick");
    // The timer vector goes to that trampoline; the LAPIC handler of the
    // IRQ table, which sees no frame, takes every tick as the kernel.
    assert!(IDT.contains(
        "idt[vectors::VECTOR_TIMER as usize]\n            \
         .set_handler_addr(addr(isr::timer_trampoline as *const ()));"
    ));
    let kernel = at(LAPIC, "crate::process::accounting::set_tick_origin(false);");
    assert!(kernel < at(LAPIC, "crate::interrupts::timer::on_timer_fire();"));
}

#[test]
fn aarch64_switches_only_on_the_return_to_el0() {
    assert!(EL0.contains("let _ = switch(SwitchIntent::Preempt);"));
    assert_eq!(IRQ.matches("at_el0_return()").count(), 1);
    assert!(IRQ.contains("    if from_user {\n        super::el0_return::at_el0_return();"));
    assert!(!preempts(ARM_TICK) && !preempts(IRQ), "the tick itself never switches");
}

#[test]
fn riscv64_never_switches_at_a_tick() {
    assert!(!preempts(RV_TICK) && !preempts(RV_IRQ));
    assert!(!preempts(SCHED_TICK), "the shared tick only asks for a reschedule");
}

fn walk(dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).expect("kernel source readable").flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("SwitchIntent::Preempt") {
                out.push(path.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

/// The preempting switch is asked for in exactly the two places above and
/// carried out by the switch contract; a new site must come past this test.
#[test]
fn the_preempting_switch_has_no_other_site() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut found = Vec::new();
    walk(&src, &mut found);
    found.sort();
    let tails: Vec<&str> = found.iter().map(|p| &p[p.find("/src/").unwrap_or(0) + 5..]).collect();
    let want = [
        "arch/aarch64/exceptions/handlers/el0_return.rs",
        "interrupts/timer/tick.rs",
        "process/scheduler/contract/backend.rs",
    ];
    assert_eq!(tails, want);
}
