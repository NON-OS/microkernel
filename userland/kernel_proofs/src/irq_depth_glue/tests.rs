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
const IRQ_TIMER: &str = include_str!("../../../../src/interrupts/handlers/irq/timer.rs");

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
/// work that can switch away: on_timer_fire from the trampoline (the one
/// entry for a timer interrupt, which re-arms the one-shot
/// timer, then runs the tick or the sleepers' sweep, either of which can
/// switch), on_timer_interrupt from the IRQ 0 handler.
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
    scoped_before_the_tick(IRQ_TIMER, "timer::on_timer_interrupt();");
}
