// NONOS Operating System (AGPL-3.0-or-later)
//! The same line API with a GIC in service: every call goes to the GIC, over
//! its own SPIs only, and a line taken with no handler is reported.

use crate::arch::aarch64::interrupt_controller::lines;
use crate::arch::fdt::find::platform::IrqSource;
use crate::hardware::broker::irq::aarch64::poll;
use crate::hardware::broker::irq::errors::IrqBindError;
use crate::irq_bench::{bench, bind_line, gic, is_open, OTHER_SPI, SPI, SSD, SSD_IRQ};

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
    assert_eq!(lines::line_of(IrqSource::Spi(41)), Some(41));
    assert_eq!(lines::line_of(IrqSource::Aic { die: 0, number: 9 }), None);
}

#[test]
fn a_pci_function_is_given_the_line_its_record_names_and_no_other() {
    let _turn = bench(false);
    assert_eq!(bind_line(4, OTHER_SPI), Err(IrqBindError::NotDeviceIrq), "in the map, of another");
    assert!(gic::CALLS.lock().unwrap().is_empty());
    assert!(bind_line(4, SPI).is_ok() && bind_line(5, OTHER_SPI).is_ok());
}

#[test]
fn a_line_is_masked_before_its_interrupt_is_counted() {
    let _turn = bench(false);
    let grant = bind_line(4, SPI).unwrap();
    *gic::WATCH.lock().unwrap() = Some((74, grant));
    assert!(lines::serve(SPI));
    *gic::WATCH.lock().unwrap() = None;
    assert_eq!(*gic::SEQ_AT_MASK.lock().unwrap(), Some(0), "a poller could have acknowledged");
    assert_eq!(poll::poll(74, grant).unwrap().seq, 1);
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
