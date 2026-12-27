// NONOS Operating System (AGPL-3.0-or-later)
//! A controller that came up before the firmware declared any touchpad
//! reads the declarations again, further apart each time, and binds the pad
//! once one names it; a machine with none costs a read a minute at most.

use crate::late_rule::{late_rest_ms, LATE_REST_MAX_MS};

const RUN: &str = include_str!("../../capsule_driver_i2c_pci/src/setup/sequence/run.rs");
const LATE: &str = include_str!("../../capsule_driver_i2c_pci/src/setup/sequence/late.rs");
const RUNNER: &str = include_str!("../../capsule_driver_i2c_pci/src/server/runner.rs");

#[test]
fn the_rest_doubles_from_a_second_to_a_minute() {
    assert_eq!(late_rest_ms(0), 1_000);
    assert_eq!(late_rest_ms(1), 2_000);
    assert!((0..5).all(|n| late_rest_ms(n) < late_rest_ms(n + 1)));
    assert_eq!(late_rest_ms(6), LATE_REST_MAX_MS);
    assert_eq!(late_rest_ms(u32::MAX), LATE_REST_MAX_MS);
    let (mut spent, mut asks) = (0u64, 0u32);
    while spent < 3_600_000 {
        spent += late_rest_ms(asks);
        asks += 1;
    }
    assert!(asks < 70, "{asks} reads in an hour");
}

#[test]
fn only_a_controller_with_no_declaration_at_all_waits_for_one() {
    let last = RUN.find("driver.reach.set(driver.fallback);").expect("the last resort");
    assert!(RUN[last..].starts_with(
        "driver.reach.set(driver.fallback);\n            driver.declared_none = targets.is_empty();"
    ));
    assert_eq!(RUN.matches("declared_none").count(), 1, "only the last resort waits");
}

#[test]
fn a_late_declaration_binds_as_setup_does_and_ends_the_wait() {
    let named = LATE.find("targets.iter().find(|tg| tg.names(dev))").expect("names this one");
    let bound = LATE.find("bind(driver, dev, tg, Presence::Absent, targets)").expect("bound");
    assert!(named < bound && LATE[bound..].contains("bound.declared_none = false;"));
    let asked = RUNNER.find("if driver.declared_none && due.expired() {").expect("asked");
    let late = RUNNER.find("crate::setup::bind_late(driver, &dev);").expect("bound late");
    let rest = RUNNER.rfind("due = Deadline::after_ms(late_rest_ms(asks));").expect("rested");
    let served = RUNNER.find("ipc_recv_from(SERVICE_INBOX").unwrap();
    assert!(asked < late && late < rest && rest < served, "before each receive");
}
