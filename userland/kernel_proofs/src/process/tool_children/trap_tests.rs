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

//! A flagged thread returns to no user instruction from a trap
//! (adr/0006-clang-lld-image-bound-tool-children.md, the backstop): each
//! arch parks it once the trap is served, x86_64 in the shims of the live
//! table save on an IST stack, where a parked CPU would stand on a stack
//! the next trap of that vector resets.

use super::super::local_build::{at, body};

const TRAMPOLINES: &str = include_str!("../../../../../src/arch/x86_64/asm/exceptions.S");
const IST: &str = include_str!("../../../../../src/interrupts/idt/table_ist.rs");
const SHIMS: [&str; 3] = [
    include_str!("../../../../../src/interrupts/isr/trampolines/shims/faults.rs"),
    include_str!("../../../../../src/interrupts/isr/trampolines/shims/errors.rs"),
    include_str!("../../../../../src/interrupts/isr/trampolines/shims/irqs.rs"),
];
const LEAVE: &str =
    include_str!("../../../../../src/interrupts/isr/trampolines/shims/user_return.rs");
const SYNC: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/sync.rs");
const IRQ: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/irq.rs");
const FIQ: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/fiq.rs");
const RISCV: &str = include_str!("../../../../../src/arch/riscv64/interrupts/handlers/dispatch.rs");

const PARKS: &str = "crate::process::exit::park_if_ending();";

/// Each trampoline of the live table with the shim it calls, from the
/// `TRAMP_NOERR` and `TRAMP_ERR` lines; the timer has its own path.
fn shims() -> Vec<(&'static str, &'static str)> {
    TRAMPOLINES
        .lines()
        .filter(|l| l.starts_with("TRAMP_NOERR") || l.starts_with("TRAMP_ERR"))
        .filter_map(|l| {
            let mut words = l.split_whitespace().skip(1);
            Some((words.next()?, words.next()?))
        })
        .collect()
}

/// Whether the live table gives `tramp` an IST stack: its gate is followed
/// by `set_stack_index`.
fn on_ist_stack(tramp: &str) -> bool {
    let gate = format!("isr::{tramp} as *const ()))");
    IST.find(&gate)
        .is_some_and(|k| IST[k + gate.len()..].trim_start().starts_with(".set_stack_index("))
}

fn shim_body(name: &str) -> &'static str {
    let head = format!("extern \"C\" fn {name}(");
    let src = SHIMS.iter().find(|s| s.contains(&head)).unwrap_or_else(|| panic!("no {name}"));
    body(src, &head)
}

#[test]
fn a_shim_off_an_ist_stack_parks_and_one_on_it_leaves_the_thread_to_the_tick() {
    let shims = shims();
    assert!(shims.len() >= 19, "every vector read: {}", shims.len());
    let mut on_ist = 0;
    for (tramp, shim) in shims {
        let ist = on_ist_stack(tramp);
        on_ist += usize::from(ist);
        let f = shim_body(shim);
        assert_eq!(f.contains("leave(f);"), !ist, "{shim}");
        if !ist {
            assert!(f.trim_end().ends_with("leave(f);"), "last, once served: {shim}");
        }
    }
    assert_eq!(on_ist, 3, "#DB, #GP and #PF reach a shim on an IST stack");
}

#[test]
fn the_way_back_parks_only_a_trap_from_user() {
    let f = body(LEAVE, "pub(super) fn leave(");
    assert!(at(f, "code_segment & 3 == 3") < at(f, PARKS));
}

#[test]
fn an_aarch64_or_riscv64_trap_from_user_parks_a_flagged_thread_once_served() {
    let f = body(SYNC, "pub(crate) unsafe extern \"C\" fn aarch64_exc_sync_lower(");
    assert!(at(f, "serve_lower(frame);") < at(f, PARKS));
    for (src, head) in [(IRQ, "aarch64_exc_irq_lower("), (FIQ, "aarch64_exc_fiq_lower(")] {
        let f = body(src, &format!("pub(crate) unsafe extern \"C\" fn {head}"));
        assert!(at(f, "save_user_frame(frame);") < at(f, PARKS));
        assert!(f.trim_end().trim_end_matches('}').trim_end().ends_with(PARKS), "last: {head}");
    }
    let f = body(RISCV, "pub(super) unsafe extern \"C\" fn riscv64_trap_dispatch(");
    let user = at(f, "if frame.is_from_user() {");
    assert!(at(f, "exception::dispatch(code, frame)") < user && user < at(f, PARKS));
}
