// NONOS Operating System (AGPL-3.0-or-later)
//! Interrupts firmware gave a route of their own, read from IRQ_CFG at
//! 0x10000 and a word an interrupt, by hand.

use crate::aic_model::V3_DIE_STRIDE;
use crate::aic_model_regs::{v1, v3};
use crate::apple::aic_route::Routed;

#[test]
fn nothing_is_routed_until_firmware_says_so() {
    let (m, aic) = v3();
    assert_eq!(aic.routed(), None);
    // The delay of an interrupt, in bits 7:5, is no route.
    m.borrow_mut().regs.insert(0x10000, 0xe0);
    assert_eq!(aic.routed(), None);
}

#[test]
fn the_first_is_named_and_all_are_counted_on_every_die() {
    let (m, aic) = v3();
    for (at, config) in [(39, 0xe2), (7, 0x1)] {
        m.borrow_mut().regs.insert(0x10000 + 4 * at, config);
    }
    m.borrow_mut().regs.insert(0x10000 + V3_DIE_STRIDE + 4 * 3, 0xf);
    assert_eq!(aic.routed(), Some(Routed { count: 3, die: 0, irq: 7, target: 1 }));
    assert!(m.borrow().writes.is_empty(), "read only");
    // The table has room for 64 and the AIC has 40.
    m.borrow_mut().regs.insert(0x10000 + 4 * 40, 1);
    assert_eq!(aic.routed().unwrap().count, 3);
}

#[test]
fn each_of_the_four_bits_is_a_route() {
    for target in [1, 2, 4, 8] {
        let (m, aic) = v3();
        m.borrow_mut().regs.insert(0x10000, 0xe0 | target);
        assert_eq!(aic.routed().map(|r| r.target), Some(target));
    }
}

#[test]
fn aic1_gives_each_to_a_cpu_and_reports_none() {
    let (m, aic) = v1();
    m.borrow_mut().regs.insert(0x3000, 1);
    assert_eq!(aic.routed(), None);
}
