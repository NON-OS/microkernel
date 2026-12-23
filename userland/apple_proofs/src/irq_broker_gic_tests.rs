// NONOS Operating System (AGPL-3.0-or-later)
//! The same line API with a GIC in service: every call goes to the GIC, over
//! its own SPIs only, and a line let go of while it is taken is closed.

use std::sync::Mutex;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::Duration;

use crate::arch::aarch64::interrupt_controller::{after_no_handler, lines};
use crate::arch::fdt::find::platform::IrqSource;
use crate::hardware::broker::irq::aarch64::{ack, poll, release};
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
fn a_line_let_go_of_while_it_is_taken_is_closed() {
    let _turn = bench(false);
    let grant = bind_line(4, SPI).unwrap();
    // Another CPU lets go of it after this one took its interrupt, and an
    // acknowledge that was already past its checks opens it once more.
    release::unmap_grant(74, grant).unwrap();
    lines::open(SPI);
    assert!(lines::serve(SPI), "left for the fatal path");
    assert_eq!(gic::CALLS.lock().unwrap().last(), Some(&("disable", SPI)));
}

#[test]
fn a_line_claimed_again_meanwhile_stays_open_for_its_new_holder() {
    let _turn = bench(false);
    let grant = bind_line(4, SPI).unwrap();
    assert!(after_no_handler(SPI));
    assert_eq!(gic::CALLS.lock().unwrap().last(), Some(&("enable", SPI)));
    assert!(ack::ack_grant(74, grant).is_ok());
}

static OTHER_CPU: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

#[test]
fn a_line_claimed_while_it_is_being_closed_is_opened_after() {
    let _turn = bench(false);
    *gic::MEANWHILE.lock().unwrap() = Some(|| {
        let claim = || assert!(bind_line(4, SPI).is_ok());
        *OTHER_CPU.lock().unwrap() = Some(spawn(claim));
        // Long enough for an open that does not wait to land before the close.
        sleep(Duration::from_millis(100));
    });
    assert!(lines::serve(SPI));
    OTHER_CPU.lock().unwrap().take().unwrap().join().unwrap();
    assert_eq!(gic::CALLS.lock().unwrap().last(), Some(&("enable", SPI)));
}

#[test]
fn only_what_a_holder_can_let_go_of_is_closed() {
    let _turn = bench(false);
    // A message whose holder went is over with its one edge.
    assert!(lines::serve(8192) && lines::serve(8192 + 1023));
    // IPIs, the lines of a CPU, and numbers the kernel hands to nobody.
    assert!([0, 15, 16, 30, 31, 1020, 1023, SSD, 8191, 8192 + 1024]
        .iter()
        .all(|&line| !lines::serve(line)));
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
