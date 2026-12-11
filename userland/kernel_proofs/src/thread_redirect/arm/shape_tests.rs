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

//! The aarch64 delivery and resume, read from the source of the kernel, as
//! fpu_entry_tests.rs reads those of x86_64: the order of each step, TPIDR2_EL0
//! kept and put back, and a thread mid-SME redirected at once, never made
//! to wait or ended with SIGILL.

const HELD: &str = include_str!("../../../../../src/arch/aarch64/fpu/held.rs");
const SWITCH: &str = include_str!("../../../../../src/arch/aarch64/fpu/switch.rs");
const TICK: &str = include_str!("../../../../../src/process/redirect/tick.rs");
const IRQ: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/irq.rs");
const FIQ: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/fiq.rs");
const MODS: &str = include_str!("../../../../../src/process/mod.rs");

/// The offsets of `steps` in `src` from `from` on, each found and in order.
fn in_order(src: &str, from: &str, steps: &[&str]) {
    let body = &src[src.find(from).expect(from)..];
    let at: Vec<usize> = steps.iter().map(|s| body.find(s).expect(s)).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{from}: {steps:?} at {at:?}");
}

fn body<'a>(src: &'a str, from: &str) -> &'a str {
    let b = &src[src.find(from).expect(from)..];
    &b[..b.find("\n}\n").expect("end")]
}

#[test]
fn delivery_keeps_then_cleans_then_enters() {
    in_order(
        TICK,
        "pub unsafe fn on_user_tick",
        &["fpu_keep_into(", "fpu_clean();", "tick_enter("],
    );
}

#[test]
fn the_keep_reads_tpidr2_stores_sme_then_saves_fp_and_moves_the_area() {
    let steps = [
        "sme_tpidr2::keep(s)",
        "sme_switch::out(s)",
        "save(&mut s.ctx)",
        "s.sme.give(&mut h.sme)",
        "sme_tpidr2::put(s)",
    ];
    in_order(HELD, "pub fn keep_into", &steps);
}

#[test]
fn op_2_discards_the_handlers_sme_then_puts_the_thread_back_as_a_switch_in() {
    let steps = ["sme_tpidr2::discard(s)", "s.sme.take_back(&mut h.sme)", "switch::in_slot(s)"];
    in_order(HELD, "pub fn give_back", &steps);
    // The switch-in writes TPIDR2_EL0, loads Q, FPSR and FPCR, then SME over them.
    in_order(
        SWITCH,
        "fn in_slot",
        &["sme_tpidr2::put(slot)", "restore(&slot.ctx)", "back_in(slot)"],
    );
}

#[test]
fn a_thread_mid_sme_is_never_made_to_wait_or_killed() {
    for gone in ["keepable", "mark(tid, || None)"] {
        assert!(!TICK.contains(gone), "the tick still waits on SME: {gone}");
    }
    for f in ["pub fn keep_into", "pub fn give_back"] {
        let b = body(HELD, f);
        for gone in ["refuse_if_sme_live", "SIGILL", "terminate", "Box::new", "alloc("] {
            assert!(!b.contains(gone), "{f} has {gone}");
        }
    }
}

#[test]
fn both_el0_tick_vectors_deliver_after_the_guest_hook() {
    for (name, src) in [("irq", IRQ), ("fiq", FIQ)] {
        let foreign = src.find("process::foreign::on_user_tick(frame, ())").expect(name);
        let native = src.find("process::redirect::on_user_tick(frame, ())").expect(name);
        assert!(foreign < native, "{name}");
    }
    let served = MODS.find(
        "#[cfg(any(target_arch = \"x86_64\", target_arch = \"aarch64\"))]\npub mod redirect;",
    );
    assert!(served.is_some(), "aarch64 has the call, riscv64 the ENOSYS stand-in");
}
