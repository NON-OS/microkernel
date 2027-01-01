// NONOS Operating System (AGPL-3.0-or-later)
//! What the register of a power domain says, and that the report reads it only.

use crate::apple::power_state::is_on;

const REPORT: &str = include_str!("../../../src/arch/aarch64/apple/power_report.rs");

#[test]
fn a_domain_is_on_by_the_state_it_is_in() {
    assert!(is_on(0xff), "asked for and there");
    assert!(is_on(0xf0), "there, off asked for");
    assert!(!is_on(0x0f), "asked for and not there yet");
    assert!(!is_on(0x4f), "its clock gated by software");
    assert!(!is_on(0));
}

#[test]
fn one_the_hardware_gates_by_itself_is_on_while_on_is_asked_for() {
    let auto = 1 << 28;
    assert!(is_on(auto | 0x4f));
    assert!(!is_on(auto | 0x40));
}

#[test]
fn the_report_writes_no_register() {
    assert!(REPORT.contains("read_volatile") && !REPORT.contains("write"));
}
