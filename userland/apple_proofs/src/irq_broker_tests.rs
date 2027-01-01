// NONOS Operating System (AGPL-3.0-or-later)
//! A device interrupt from an AIC of the size of that of an M5, through the
//! broker of the kernel: bound, delivered once, held until its driver
//! acknowledges it, and masked for good once let go of.

use crate::arch::aarch64::interrupt_controller::{after_no_handler, deliver, lines};
use crate::arch::fdt::find::platform::IrqSource;
use crate::hardware::broker::described::irqs::DescribedIrqs;
use crate::hardware::broker::irq::aarch64::{ack, poll, release};
use crate::hardware::broker::irq::errors::{IrqBindError, IrqError};
use crate::irq_bench::{bench, bind_line, is_open, SSD, SSD_IRQ, TICK, USB, USB_IRQ};
use crate::irq_bench_chip::CHIP;

fn raise(irq: u32) {
    CHIP.lock().unwrap().raised.insert(irq);
}

#[test]
fn an_interrupt_is_counted_once_and_held_until_it_is_acknowledged() {
    let _turn = bench(true);
    let grant = bind_line(1, SSD).unwrap();
    assert!(is_open(SSD_IRQ));
    raise(SSD_IRQ);
    assert_eq!(deliver(|| ()), Some(true));
    assert!(!is_open(SSD_IRQ), "the end of interrupt must not open a line held for its driver");
    assert_eq!(deliver(|| ()), None, "still raised, and masked");
    assert_eq!(poll::poll(71, grant).unwrap().seq, 1);
    ack::ack_grant(71, grant).unwrap();
    assert_eq!(deliver(|| ()), Some(true));
    assert_eq!(poll::poll(71, grant).unwrap().seq, 2);
}

#[test]
fn an_interrupt_the_tree_names_has_the_line_of_the_aic_or_none() {
    let _turn = bench(true);
    let line = |die, number| lines::line_of(IrqSource::Aic { die, number });
    assert_eq!((line(0, SSD_IRQ), line(0, USB_IRQ)), (Some(SSD), Some(USB)));
    assert_eq!((line(0, 1615), line(1, 0)), (None, None), "past what the AIC reports");
    assert_eq!(lines::line_of(IrqSource::Spi(41)), None, "no GIC is in service");
}

#[test]
fn only_the_holder_acknowledges() {
    let _turn = bench(true);
    let grant = bind_line(1, SSD).unwrap();
    raise(SSD_IRQ);
    deliver(|| ());
    assert_eq!(ack::ack_grant(72, grant), Err(IrqError::NotHolder));
    assert!(!is_open(SSD_IRQ));
}

#[test]
fn a_line_let_go_of_while_it_is_served_stays_masked() {
    let _turn = bench(true);
    let grant = bind_line(1, SSD).unwrap();
    raise(SSD_IRQ);
    let released = || release::unmap_grant(71, grant).unwrap();
    assert_eq!(deliver(released), Some(true), "not a stray interrupt");
    assert!(!is_open(SSD_IRQ));
    assert_eq!(ack::ack_grant(71, grant), Err(IrqError::UnknownGrant));
    // The next holder starts from a line of its own.
    let next = bind_line(1, SSD).unwrap();
    assert!(is_open(SSD_IRQ));
    assert_eq!(poll::poll(71, next).unwrap().seq, 0);
}

#[test]
fn letting_go_of_a_quiet_line_masks_it() {
    let _turn = bench(true);
    let grant = bind_line(1, SSD).unwrap();
    assert!(is_open(SSD_IRQ));
    release::unmap_grant(71, grant).unwrap();
    assert!(!is_open(SSD_IRQ));
}

#[test]
fn a_line_claimed_since_no_handler_was_found_is_left_to_its_new_holder() {
    let _turn = bench(true);
    bind_line(2, USB).unwrap();
    assert!(after_no_handler(USB));
    assert!(is_open(USB_IRQ));
}

#[test]
fn an_open_line_no_one_holds_is_closed_and_an_ipi_no_one_holds_is_not_excused() {
    let _turn = bench(true);
    lines::open(USB);
    raise(USB_IRQ);
    assert_eq!(deliver(|| ()), Some(true));
    assert!(!is_open(USB_IRQ));
    assert!(!lines::serve(3) && !lines::serve(TICK), "nothing lets go of these");
}

#[test]
fn a_device_is_given_its_own_line_and_no_other() {
    let _turn = bench(true);
    // The line of another device, one no device has, one past the AIC, the
    // tick, an IPI and an answer of a GIC.
    for line in [USB, SSD + 1, 1024 + 1615, TICK, 3, 1020] {
        assert_eq!(bind_line(1, line), Err(IrqBindError::NotDeviceIrq), "line {line}");
    }
    assert_eq!(bind_line(3, TICK), Err(IrqBindError::NotDeviceIrq), "a record naming the tick");
    assert!(CHIP.lock().unwrap().open.is_empty());
}

#[test]
fn a_device_is_given_every_line_its_node_lists() {
    let _turn = bench(true);
    let (a, b) = (bind_line(1, SSD).unwrap(), bind_line(1, SSD + 2).unwrap());
    assert!(is_open(SSD_IRQ) && is_open(SSD_IRQ + 2) && !is_open(SSD_IRQ + 1));
    raise(SSD_IRQ + 2);
    assert_eq!(deliver(|| ()), Some(true));
    let seq = |grant| poll::poll(71, grant).unwrap().seq;
    assert_eq!((seq(a), seq(b)), (0, 1));
    assert_eq!(bind_line(2, SSD + 2), Err(IrqBindError::NotDeviceIrq), "the line of another");
}

#[test]
fn a_record_names_the_first_line_of_the_node_or_none() {
    let mut irqs = DescribedIrqs([None; 8]);
    assert_eq!(irqs.first(), 0);
    irqs.0[1] = Some((USB, true));
    assert_eq!((irqs.first(), irqs.trigger(USB)), (0, Some(true)));
    irqs.0[0] = Some((SSD, false));
    assert_eq!((irqs.first(), irqs.trigger(SSD), irqs.trigger(SSD + 1)), (SSD, Some(false), None));
}

#[test]
fn a_second_bind_is_refused_and_leaves_the_first_open() {
    let _turn = bench(true);
    bind_line(1, SSD).unwrap();
    assert_eq!(bind_line(1, SSD), Err(IrqBindError::AlreadyBound));
    assert!(is_open(SSD_IRQ));
}

#[test]
fn a_core_is_named_at_its_first_shared_line_and_never_again() {
    let _turn = bench(true);
    let grant = bind_line(1, SSD).unwrap();
    for _ in 0..3 {
        raise(SSD_IRQ);
        assert_eq!(deliver(|| ()), Some(true));
        ack::ack_grant(71, grant).unwrap();
    }
    // Once for the life of this CPU, whichever test ran first.
    let said = crate::sys::serial::SAID.lock().unwrap();
    let named = said.iter().filter(|l| l.starts_with("[AIC] cpu 0 takes shared lines, first "));
    assert_eq!(named.count(), 1);
}
