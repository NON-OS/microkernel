// NONOS Operating System (AGPL-3.0-or-later)
//! The two interrupts of the unit: wired as edges, and raised only when the
//! tree names them and the interrupt controller takes them.

use crate::bench::*;
use crate::driver_tests::unit_alone;
use crate::smmu::bring_up;
use crate::watch::{EDGES, ENABLED, LOG, REFUSED, STUCK, WIRED};

const IRQ_CTRL: u64 = 0x50;
const IRQ_CTRLACK: u64 = 0x54;
const GERROR: u64 = 0x60;

#[test]
fn both_are_wired_as_edges_and_the_handler_reports() {
    unit_alone(|| {
        start();
        assert_eq!((EDGES.take(), ENABLED.take()), (vec![106, 109], vec![106, 109]));
        assert!(LOG.take().is_empty(), "nothing to say");
        reg(GERROR, 1 << 2);
        let wired = WIRED.take();
        wired[1].1(109);
        assert_eq!(LOG.take(), ["[SMMU] global error 0x4"]);
    });
}

#[test]
fn a_line_the_tree_does_not_name_stays_off() {
    for (eventq, gerror, left, on) in [(0, 109, 109, 1), (106, 0, 106, 1 << 2)] {
        unit_alone(|| {
            describe_as(true, eventq, gerror);
            bring_up().unwrap();
            assert_eq!((EDGES.take(), ENABLED.take()), (vec![left], vec![left]));
            assert_eq!(get::<u32>(IRQ_CTRL), on);
        });
    }
}

#[test]
fn a_line_nobody_handles_is_not_raised_and_that_is_said() {
    unit_alone(|| {
        describe_unit();
        REFUSED.set(106);
        bring_up().unwrap();
        assert_eq!((ENABLED.take(), get::<u32>(IRQ_CTRL)), (vec![109], 1));
        assert_eq!(LOG.take(), ["[SMMU] interrupt 106 not routed"]);
    });
}

#[test]
fn a_unit_that_keeps_its_interrupts_off_still_serves_and_that_is_said() {
    unit_alone(|| {
        describe_unit();
        STUCK.set(Some(IRQ_CTRLACK));
        bring_up().unwrap();
        assert_eq!(LOG.take().len(), 1);
    });
}
