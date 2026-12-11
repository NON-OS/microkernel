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

const PAGE_FAULT: &str =
    include_str!("../../../../src/interrupts/handlers/exceptions/page_fault.rs");
const TRAMPOLINE: &str = include_str!("../../../../src/interrupts/isr/timer_trampoline/handler.rs");
const IDT_IRQS: &str = include_str!("../../../../src/interrupts/idt/table_irqs.rs");
const APIC_TICK: &str =
    include_str!("../../../../src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn the_page_fault_guard_drops_before_the_user_kill() {
    let take = at(PAGE_FAULT, "let guard = set_interrupt_context();");
    let drop = at(PAGE_FAULT, "drop(guard);");
    let kill = at(PAGE_FAULT, "        terminate_user_process(&ctx);");
    assert!(take < usize::MAX && drop < usize::MAX && kill < usize::MAX, "a call is missing");
    assert!(take < drop && drop < kill, "the guard must drop before the kill");
}

/// The guard lives in a block that closes before `tick_call`, the tick
/// work that can switch away: on_timer_fire, the one entry for a timer
/// interrupt since 176a78dc2, which re-arms the one-shot timer, then runs
/// the tick or the sleepers' sweep, either of which can switch.
fn scoped_before_the_tick(src: &str, tick_call: &str) {
    let take = at(src, "set_interrupt_context();");
    let tick = at(src, tick_call);
    assert!(take < usize::MAX && tick < usize::MAX, "a call is missing");
    let between = &src[take..tick];
    let opens = between.matches('{').count();
    let closes = between.matches('}').count();
    assert!(closes > opens, "the guard's block must close before the tick work");
    assert!(!src[tick..].contains("drop(_ctx"), "no guard is dropped after the tick");
}

#[test]
fn the_timer_guards_end_before_the_tick_can_switch() {
    scoped_before_the_tick(TRAMPOLINE, "timer::on_timer_fire();");
}

/// Every way a timer interrupt enters ends in on_timer_fire, which re-arms
/// the one-shot timer before the tick. The timer vector of the IDT is the
/// trampoline, the handler of the APIC dispatcher calls on_timer_fire, and no
/// code outside tick.rs reaches on_timer_interrupt by itself: an entry that
/// did would run a tick and never arm the next one, and the CPU timer
/// would stop.
#[test]
fn every_timer_entry_re_arms_through_on_timer_fire() {
    assert!(IDT_IRQS.contains(
        "idt[vectors::VECTOR_TIMER as usize]\n            .set_handler_addr(addr(isr::timer_trampoline as *const ()));"
    ));
    assert!(APIC_TICK.contains("crate::interrupts::timer::on_timer_fire();"));
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut stack = vec![src.clone()];
    let mut callers = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the kernel's src/") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("interrupts/timer/tick.rs")
                && std::fs::read_to_string(&path).unwrap_or_default().contains("on_timer_interrupt()")
            {
                callers.push(path.strip_prefix(&src).unwrap_or(&path).display().to_string());
            }
        }
    }
    assert!(callers.is_empty(), "a timer entry that does not re-arm: {callers:?}");
}
