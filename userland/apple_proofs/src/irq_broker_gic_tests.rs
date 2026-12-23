// NONOS Operating System (AGPL-3.0-or-later)
//! The same line API with a GIC in service: every call goes to the GIC, over
//! its own SPIs only, and a line taken with no handler is reported.

use crate::arch::aarch64::interrupt_controller::lines;
use crate::irq_bench::{bench, gic, is_open, SSD, SSD_IRQ};

#[test]
fn a_gic_keeps_its_calls_and_its_range() {
    let _turn = bench(false);
    lines::set_trigger(41, true).unwrap();
    lines::open(41);
    lines::mask(41);
    let calls = [("configure", 41), ("enable", 41), ("disable", 41)];
    assert_eq!(*gic::CALLS.lock().unwrap(), calls);
    assert!(lines::is_shared(32) && lines::is_shared(1019));
    assert!([31, 1020, 1024, SSD].iter().all(|&l| !lines::is_shared(l)));
    assert!(!is_open(SSD_IRQ));
}

#[test]
fn a_gic_line_with_no_handler_is_reported() {
    let _turn = bench(false);
    assert!(!lines::serve(41) && !lines::serve(SSD));
}

#[test]
fn an_aic_is_never_driven_as_a_gic() {
    let _turn = bench(true);
    lines::set_trigger(SSD, false).unwrap();
    lines::open(SSD);
    assert!(is_open(SSD_IRQ));
    lines::mask(SSD);
    assert!(!is_open(SSD_IRQ));
    assert!(
        lines::set_trigger(1024 + 1615, false).is_err() && lines::set_trigger(3, false).is_err()
    );
    assert!(gic::CALLS.lock().unwrap().is_empty());
}
