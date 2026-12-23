// NONOS Operating System (AGPL-3.0-or-later)
//! The driver lines and events against the model AIC: a line masks its
//! own bit, a taken interrupt stays masked until it is finished, an
//! interrupt without a line stays masked, and the IPIs of AIC1 are acknowledged.

use crate::aic_model::{Model, Window, V3_DIE_STRIDE, V3_MASK_CLR, V3_MASK_SET};
use crate::aic_model_regs::{v1, v3, Handle};
use crate::apple::aic::{Aic, Taken};
use crate::apple::aic_event::LINE_END;
use crate::apple::aic_layout::Revision;
use crate::apple::aic_open::OpenLines;

#[test]
fn a_line_masks_and_unmasks_exactly_its_own_bit() {
    let (m, aic) = v3();
    aic.reset();
    // Line 32 + 40 + 33: die 1, interrupt 33, the second word bit 1.
    assert!(aic.unmask(105));
    assert_eq!(m.borrow().writes.last(), Some(&(V3_MASK_CLR + V3_DIE_STRIDE + 4, 1 << 1)));
    assert!(!m.borrow().is_masked(1, 33));
    assert!(m.borrow().is_masked(0, 33));
    assert!(aic.mask(105));
    assert_eq!(m.borrow().writes.last(), Some(&(V3_MASK_SET + V3_DIE_STRIDE + 4, 1 << 1)));
}

#[test]
fn lines_no_aic_interrupt_is_behind_are_left_alone() {
    let (m, aic) = v3();
    let before = m.borrow().writes.len();
    let mut open = OpenLines::new();
    for line in [0, 15, 27, 30, 31, 32 + 80, 1019, 1020, 1023, 1024, LINE_END] {
        assert!(!aic.mask(line) && !aic.unmask(line) && !aic.reaches(line), "line {line}");
        assert!(!open.open(&aic, line) && !open.close(&aic, line) && !open.is_open(line));
    }
    assert_eq!(m.borrow().writes.len(), before);
}

#[test]
fn a_taken_interrupt_stays_masked_until_it_is_finished() {
    let (m, aic) = v3();
    aic.reset();
    m.borrow_mut().pending.push((0, 7));
    assert_eq!(aic.take(), Taken::Nothing, "masked, so not delivered");
    let mut open = OpenLines::new();
    assert!(open.open(&aic, 39));
    assert_eq!(aic.take(), Taken::Line(39));
    assert!(m.borrow().is_masked(0, 7));
    // Raised again while being served: held until the end of interrupt.
    m.borrow_mut().pending.push((0, 7));
    assert_eq!(aic.take(), Taken::Nothing);
    open.finish(&aic, 39);
    assert_eq!(aic.take(), Taken::Line(39));
    // Closed while it is served: the end of interrupt leaves it masked.
    assert!(open.close(&aic, 39) && !open.is_open(39));
    m.borrow_mut().pending.push((0, 7));
    open.finish(&aic, 39);
    assert!(m.borrow().is_masked(0, 7));
}

#[test]
fn an_interrupt_with_no_line_stays_masked() {
    // One die of 0x1020 interrupts: lines run out at interrupt 4095.
    let m = Model::new(Revision::V3, 0x1020, 0x1020 | (1 << 24));
    let aic = Aic::probe(
        Revision::V3,
        Handle(m.clone(), Window::Core),
        0x20000,
        Handle(m.clone(), Window::Events),
        4,
    )
    .unwrap();
    m.borrow_mut().pending.push((0, 4095));
    assert_eq!(aic.take(), Taken::Line(LINE_END - 1));
    m.borrow_mut().pending.push((0, 4096));
    assert_eq!(aic.take(), Taken::Stranded { die: 0, irq: 4096 });
    assert!(m.borrow().is_masked(0, 4096));
    assert!(!aic.unmask(LINE_END), "no line reaches it to unmask it");
}

#[test]
fn aic1_ipis_are_acknowledged_and_masked() {
    let (m, aic) = v1();
    aic.reset_cpu();
    assert_eq!(m.borrow().writes, vec![(0x200c, 0x8000_0001), (0x2024, 0x8000_0001)]);
    m.borrow_mut().raw.push_back((4 << 16) | 1);
    assert_eq!(aic.take(), Taken::StrayIpi);
    assert_eq!(m.borrow().writes.last(), Some(&(0x200c, 0x8000_0001)));
}

#[test]
fn aic3_has_no_per_cpu_registers_and_unknown_events_are_reported() {
    let (m, aic) = v3();
    aic.reset_cpu();
    assert!(m.borrow().writes.is_empty());
    m.borrow_mut().raw.push_back(7 << 16);
    assert_eq!(aic.take(), Taken::Unknown(7 << 16));
    m.borrow_mut().raw.push_back((4 << 16) | 2);
    assert_eq!(aic.take(), Taken::StrayIpi);
    assert!(m.borrow().writes.is_empty(), "AIC3 has no IPI_ACK to write");
}
