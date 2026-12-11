// NONOS Operating System (AGPL-3.0-or-later)
//! The driver against a model AIC whose register offsets are worked out by
//! hand here, not taken from aic_layout: an AIC is refused unless its
//! registers fit the windows it was given; reset masks every interrupt on
//! every die, clears every software trigger and switches AIC2 and AIC3 on
//! without touching the other bits of CONFIG; a line masks and unmasks exactly its
//! own bit; an event read leaves its interrupt masked until it is finished;
//! an interrupt without a line stays masked; the IPIs of AIC1 are acknowledged.

use crate::aic_model::{
    Model, Window, V1_SW_CLR, V1_TARGET, V3_DIE_STRIDE, V3_END_TWO_DIES, V3_MASK_SET, V3_SW_CLR,
};
use crate::aic_model_regs::{v1, v3, Handle};
use crate::apple::aic::{Aic, Refused};
use crate::apple::aic_layout::Revision;

fn probe_v3(info1: u32, info3: u32, core: u64, events: u64) -> Result<(), Refused> {
    let m = Model::new(Revision::V3, info1, info3);
    Aic::probe(
        Revision::V3,
        Handle(m.clone(), Window::Core),
        core,
        Handle(m, Window::Events),
        events,
    )
    .map(|_| ())
}

#[test]
fn an_aic_is_refused_unless_its_registers_fit_its_windows() {
    let (info1, info3) = (40 | (1 << 24), 0x40 | (2 << 24));
    let end = u64::from(V3_END_TWO_DIES);
    assert_eq!(probe_v3(info1, info3, end, 4), Ok(()));
    assert_eq!(probe_v3(info1, info3, end - 1, 4), Err(Refused::CoreWindow));
    assert_eq!(probe_v3(info1, info3, end, 3), Err(Refused::EventWindow));
    // A second die the tables were not laid out for.
    assert_eq!(probe_v3(40 | (2 << 24), info3, 0x100000, 4), Err(Refused::Counts));
    // What the registers of a GIC distributor would read as.
    assert_eq!(probe_v3(0, 0, 0x100000, 4), Err(Refused::Counts));
}

#[test]
fn probing_writes_nothing() {
    let (m, _) = v3();
    assert!(m.borrow().writes.is_empty());
}

#[test]
fn reset_masks_every_interrupt_and_clears_every_trigger_on_every_die() {
    let (m, aic) = v3();
    aic.reset();
    let m = m.borrow();
    for die in 0..2 {
        for irq in 0..40 {
            assert!(m.is_masked(die, irq), "die {die} irq {irq} left unmasked");
        }
        for w in 0..2 {
            let off = V3_SW_CLR + die * V3_DIE_STRIDE + 4 * w;
            assert!(
                m.writes.contains(&(off, u32::MAX)),
                "SW_CLR word {w} of die {die} not cleared"
            );
        }
    }
    assert_eq!(m.regs[&0x14], 0x101, "CONFIG must gain its enable bit and keep the rest");
    // Masked before it is switched on.
    let enable = m.writes.iter().position(|&w| w == (0x14, 0x101)).unwrap();
    assert!(m.writes[..enable].iter().any(|&(o, _)| o == V3_MASK_SET + V3_DIE_STRIDE));
}

#[test]
fn reset_on_aic1_delivers_each_interrupt_to_the_first_cpu_and_leaves_config() {
    let (m, aic) = v1();
    aic.reset();
    let m = m.borrow();
    for irq in 0..0x50 {
        assert_eq!(m.regs.get(&(V1_TARGET + 4 * irq)), Some(&1));
        assert!(m.is_masked(0, irq));
    }
    assert_eq!(m.regs.get(&(V1_TARGET + 4 * 0x50)), None, "past the last interrupt");
    assert!(m.writes.contains(&(V1_SW_CLR + 4, u32::MAX)));
    assert_eq!(m.regs[&0x14], 0x100, "AIC1 has no CONFIG enable");
}
