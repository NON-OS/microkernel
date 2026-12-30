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

//! A timer firing that came more than a tenth of a second past the time it
//! was armed for, into kernel code, is said once with the address where
//! interrupts came on again, at most sixteen times a boot, and only by a
//! development kernel.

use super::rule::{held_off, late_ms, line, HELD_OFF_MS, LINES_MAX, LINE_MAX};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
const MS: u64 = 1_000_000;

fn src(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn a_firing_is_late_only_past_the_bound() {
    assert_eq!(HELD_OFF_MS, 100);
    let armed = 50_000 * MS;
    assert_eq!(late_ms(armed + HELD_OFF_MS * MS, armed), None, "at the bound");
    assert_eq!(late_ms(armed + (HELD_OFF_MS + 1) * MS, armed), Some(HELD_OFF_MS + 1));
    assert_eq!(late_ms(armed + 2_400 * MS + 7, armed), Some(2_400), "whole milliseconds");
    assert_eq!(late_ms(armed - MS, armed), None, "early");
    assert_eq!(late_ms(u64::MAX - 1, u64::MAX), None, "a timer armed for no time");
}

/// Interrupts were open for a firing taken in user mode and for one that
/// ended the idle halt: neither says they were held off.
#[test]
fn only_a_firing_into_running_kernel_code_says_interrupts_were_held_off() {
    assert!(held_off(false, false));
    assert!(!held_off(true, false));
    assert!(!held_off(false, true));
    assert!(!held_off(true, true));
}

#[test]
fn the_line_names_the_cpu_the_delay_and_the_address() {
    let mut out = [0u8; LINE_MAX];
    let n = line(&mut out, 3, 2_400, 0xffff_8000_0012_3456);
    assert_eq!(
        std::str::from_utf8(&out[..n]).unwrap(),
        "[IRQOFF] cpu 3 timer 2400 ms late, interrupts on again at rip 0xffff800000123456"
    );
    let n = line(&mut out, u64::MAX, u64::MAX, u64::MAX);
    assert!(n <= LINE_MAX);
}

/// The look sits behind the development feature and runs before the firing
/// arms the timer again, from kernel code only, a bounded number of times.
#[test]
fn only_a_development_kernel_looks_and_before_the_timer_is_armed_again() {
    let gate = "#[cfg(feature = \"nonos-dev-attest\")]";
    let gated = |path: &str, line: &str| {
        let text = src(path);
        let at = text.find(line).unwrap_or_else(|| panic!("{path}: {line}"));
        let before = text[..at].trim_end().lines().last().unwrap_or("").trim();
        assert_eq!(before, gate, "{path}: {line}");
    };
    let handler = "src/interrupts/isr/timer_trampoline/handler.rs";
    gated(handler, "crate::interrupts::timer::held_off::look(from_user, frame.rip);");
    gated("src/interrupts/timer/mod.rs", "pub(crate) mod held_off;");
    gated("src/interrupts/timer/mod.rs", "pub mod held_off_rule;");
    gated("src/arch/x86_64/interrupt/apic/preemption/wake_timer.rs", "pub fn armed_ns() -> u64 {");
    let text = src(handler);
    let look = text.find("held_off::look(from_user, frame.rip);").unwrap();
    let fire = text.find("timer::on_timer_fire();").unwrap();
    assert!(look < fire, "read before the firing arms the timer again");
    let held = src("src/interrupts/timer/held_off.rs");
    assert!(held.contains(
        "    if !held_off(from_user, crate::process::accounting::is_idle()) {\n        return;\n    }"
    ));
    assert!(held.contains("if SAID.fetch_add(1, Ordering::Relaxed) >= LINES_MAX {"));
    assert!(held.contains("try_write_line(&out[..n])"));
    assert_eq!(LINES_MAX, 16);
}
