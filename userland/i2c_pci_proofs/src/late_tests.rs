// NONOS Operating System (AGPL-3.0-or-later)
//! A controller that came up before the firmware declared any touchpad
//! reads the declarations again, further apart each time; once there are
//! any it is bound, or given the last resort's reach, the other controllers
//! they name come up beside it, and the wait ends. A machine with none costs
//! a read a minute at most.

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
    let none = LATE
        .find("if targets.is_empty() || buses.is_empty() {\n        return false;")
        .expect("waits");
    let named =
        LATE.find("match targets.iter().find(|tg| tg.names(&dev)) {").expect("names this one");
    let bound =
        LATE.find("Some(tg) => bind(driver, &dev, tg, Presence::Absent, targets),").expect("bound");
    let resort = LATE.find("driver.fallback = declared(&dev, targets);\n            driver.reach.set(driver.fallback);").expect("the last resort's reach");
    let ended = LATE.find("first.declared_none = false;").expect("the wait ends");
    assert!(none < named && named < bound && bound < resort && resort < ended);
    let asked = RUNNER
        .find("if buses.first().is_some_and(|d| d.declared_none) && due.expired() {")
        .expect("asked");
    let late = RUNNER
        .find("let ended = crate::setup::bind_late(&mut buses, &cands);")
        .expect("bound late");
    let rest = RUNNER.rfind("due = Deadline::after_ms(late_rest_ms(asks));").expect("rested");
    let served = RUNNER.find("ipc_recv_from(SERVICE_INBOX").unwrap();
    assert!(asked < late && late < rest && rest < served, "before each receive");
}

#[test]
fn every_other_named_controller_comes_up_late_as_at_setup_up_to_the_bound() {
    let ended = LATE.find("buses.insert(0, first);").expect("the first, bound or given its reach");
    let others =
        LATE.find("for i in also_named(cands, targets, buses[0].device_id) {").expect("the others");
    let full = LATE.find("if buses.len() == MAX_BUSES {\n            break;").expect("bounded");
    let up = LATE.find("buses.extend(bring_up_named(&cands[i], targets));").expect("as setup does");
    assert!(ended < others && others < full && full < up);
    // Setup brings the others up by the same call, to the same bound.
    assert!(RUN.contains("buses.extend(bring_up_named(&cands[i], targets));"));
    assert!(RUN.contains("if buses.len() == MAX_BUSES {"));
}
