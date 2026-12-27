// NONOS Operating System (AGPL-3.0-or-later)
//! The pad's interrupt line is trusted once it rang, and its trust lapses
//! after a quiet spell, so a missed ring goes back to timed reads.

use crate::trust::{Pace, Trust, TRUST_MS};

const RUN: &str = include_str!("../../capsule_driver_spi_hid/src/run.rs");

#[test]
fn a_line_not_yet_rung_is_read_by_the_timer() {
    let mut t = Trust::default();
    assert_eq!(t.pace(Some(false), 0), Pace::Timed);
    assert_eq!(t.pace(None, 10), Pace::Timed);
}

#[test]
fn a_rung_line_holds_reads_back_while_quiet() {
    let mut t = Trust::default();
    assert_eq!(t.pace(Some(true), 100), Pace::Read);
    assert_eq!(t.pace(Some(false), 100 + TRUST_MS), Pace::Wait);
}

#[test]
fn the_trust_lapses_after_a_quiet_spell_and_returns_with_a_ring() {
    let mut t = Trust::default();
    t.pace(Some(true), 100);
    assert_eq!(t.pace(Some(false), 101 + TRUST_MS), Pace::Timed, "a missed ring is read past");
    assert_eq!(t.pace(Some(false), 102 + TRUST_MS), Pace::Timed, "and stays untrusted");
    assert_eq!(t.pace(Some(true), 200 + TRUST_MS), Pace::Read);
    assert_eq!(t.pace(Some(false), 300 + TRUST_MS), Pace::Wait);
}

#[test]
fn a_line_gpio_cannot_read_is_trusted_no_more() {
    let mut t = Trust::default();
    t.pace(Some(true), 100);
    assert_eq!(t.pace(None, 110), Pace::Timed);
    assert_eq!(t.pace(Some(false), 120), Pace::Timed);
}

#[test]
fn the_loop_paces_by_the_trust() {
    assert!(RUN.contains("match state.line.pace(rang, uptime_ms()) {"));
    let wait = RUN.find("Pace::Wait => {").unwrap();
    assert!(
        RUN[wait..].starts_with("Pace::Wait => {\n                let _ = mk_idle_ms(LINE_MS);")
    );
}
