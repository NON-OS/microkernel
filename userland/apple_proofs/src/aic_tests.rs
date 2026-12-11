// NONOS Operating System (AGPL-3.0-or-later)
//! The driver against a model AIC whose register offsets are worked out by
//! hand here, not taken from aic_layout: an AIC is refused unless its
//! registers fit the windows it was given; reset masks every interrupt on
//! every die, clears every software trigger and switches AIC2 and AIC3 on
//! without touching the other bits of CONFIG; a line masks and unmasks exactly its
//! own bit; an event read leaves its interrupt masked until it is finished;
//! an interrupt without a line stays masked; the IPIs of AIC1 are acknowledged.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use crate::apple::aic::{Aic, Refused, Regs, Taken};
use crate::apple::aic_layout::Revision;

// An AIC3 with 64-interrupt tables, by hand: IRQ_CFG at 0x10000, one word an
// interrupt (0x100), then SW_SET, SW_CLR, MASK_SET, MASK_CLR and HW_STATE,
// two words each.
const V3_SW_CLR: u32 = 0x10108;
const V3_MASK_SET: u32 = 0x10110;
const V3_MASK_CLR: u32 = 0x10118;
const V3_DIE_STRIDE: u32 = 0x128;
const V3_END_TWO_DIES: u32 = 0x10000 + 2 * V3_DIE_STRIDE;
// AIC1 with its fixed 0x400-interrupt tables from TARGET_CPU at 0x3000.
const V1_SW_CLR: u32 = 0x4080;
const V1_MASK_SET: u32 = 0x4100;
const V1_MASK_CLR: u32 = 0x4180;
const V1_TARGET: u32 = 0x3000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Window {
    Core,
    Events,
}

struct Model {
    regs: BTreeMap<u32, u32>,
    mask_set: u32,
    mask_clr: u32,
    stride: u32,
    table_bytes: u32,
    event_window: Window,
    event_offset: u32,
    masked: BTreeMap<(u32, u32), bool>,
    pending: Vec<(u32, u32)>,
    raw: VecDeque<u32>,
    writes: Vec<(u32, u32)>,
}

impl Model {
    fn new(rev: Revision, info1: u32, info3: u32) -> Rc<RefCell<Model>> {
        let (mask_set, mask_clr, stride, table_bytes, event_window, event_offset) = match rev {
            Revision::V1 => (V1_MASK_SET, V1_MASK_CLR, 0, 0x80, Window::Core, 0x2004),
            _ => (V3_MASK_SET, V3_MASK_CLR, V3_DIE_STRIDE, 8, Window::Events, 0),
        };
        let mut regs = BTreeMap::new();
        regs.insert(0x4, info1);
        regs.insert(0xc, info3);
        // CONFIG with a bit firmware set that is not the enable bit.
        regs.insert(0x14, 0x100);
        Rc::new(RefCell::new(Model {
            regs,
            mask_set,
            mask_clr,
            stride,
            table_bytes,
            event_window,
            event_offset,
            masked: BTreeMap::new(),
            pending: Vec::new(),
            raw: VecDeque::new(),
            writes: Vec::new(),
        }))
    }

    /// Which (die, irq) bits a write to a mask table at `off` covers.
    fn mask_bits(&self, table: u32, off: u32, value: u32) -> Option<Vec<(u32, u32)>> {
        let rel = off.checked_sub(table)?;
        let (die, within) =
            if self.stride == 0 { (0, rel) } else { (rel / self.stride, rel % self.stride) };
        if within >= self.table_bytes {
            return None;
        }
        Some((0..32).filter(|b| value & (1 << b) != 0).map(|b| (die, 8 * within + b)).collect())
    }

    fn is_masked(&self, die: u32, irq: u32) -> bool {
        *self.masked.get(&(die, irq)).unwrap_or(&false)
    }
}

struct Handle(Rc<RefCell<Model>>, Window);

impl Regs for Handle {
    fn read(&self, offset: u32) -> u32 {
        let mut m = self.0.borrow_mut();
        if self.1 == m.event_window && offset == m.event_offset {
            if let Some(raw) = m.raw.pop_front() {
                return raw;
            }
            let found = m.pending.iter().position(|&(d, i)| !m.is_masked(d, i));
            return match found {
                Some(n) => {
                    let (die, irq) = m.pending.remove(n);
                    m.masked.insert((die, irq), true);
                    (die << 24) | (1 << 16) | irq
                }
                None => 0,
            };
        }
        assert_eq!(self.1, Window::Core, "nothing else is read from the event window");
        *m.regs.get(&offset).unwrap_or(&0)
    }

    fn write(&self, offset: u32, value: u32) {
        assert_eq!(self.1, Window::Core, "the event window is never written");
        let mut m = self.0.borrow_mut();
        m.writes.push((offset, value));
        let (set, clr) = (m.mask_set, m.mask_clr);
        if let Some(bits) = m.mask_bits(set, offset, value) {
            bits.into_iter().for_each(|b| _ = m.masked.insert(b, true));
        } else if let Some(bits) = m.mask_bits(clr, offset, value) {
            bits.into_iter().for_each(|b| _ = m.masked.insert(b, false));
        } else {
            m.regs.insert(offset, value);
        }
    }
}

/// An AIC3 with 40 interrupts on each of two dies, 64-interrupt tables.
fn v3() -> (Rc<RefCell<Model>>, Aic<Handle>) {
    let m = Model::new(Revision::V3, 40 | (1 << 24), 0x40 | (2 << 24));
    let aic = Aic::probe(
        Revision::V3,
        Handle(m.clone(), Window::Core),
        u64::from(V3_END_TWO_DIES),
        Handle(m.clone(), Window::Events),
        4,
    )
    .unwrap();
    (m, aic)
}

fn v1() -> (Rc<RefCell<Model>>, Aic<Handle>) {
    let m = Model::new(Revision::V1, 0x50, 0);
    let aic = Aic::probe(
        Revision::V1,
        Handle(m.clone(), Window::Core),
        0x10000,
        Handle(m.clone(), Window::Core),
        0x10000,
    )
    .unwrap();
    (m, aic)
}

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
    for line in [0, 15, 27, 30, 31, 32 + 80, 1019] {
        assert!(!aic.mask(line) && !aic.unmask(line), "line {line}");
    }
    assert_eq!(m.borrow().writes.len(), before);
}

#[test]
fn a_taken_interrupt_stays_masked_until_it_is_finished() {
    let (m, aic) = v3();
    aic.reset();
    m.borrow_mut().pending.push((0, 7));
    assert_eq!(aic.take(), Taken::Nothing, "masked, so not delivered");
    aic.unmask(39);
    assert_eq!(aic.take(), Taken::Line(39));
    assert!(m.borrow().is_masked(0, 7));
    // Raised again while being served: held until the end of interrupt.
    m.borrow_mut().pending.push((0, 7));
    assert_eq!(aic.take(), Taken::Nothing);
    aic.finish(39);
    assert_eq!(aic.take(), Taken::Line(39));
}

#[test]
fn an_interrupt_with_no_line_stays_masked() {
    // One die of 0x3f0 interrupts: lines run out at 1019, interrupt 987.
    let m = Model::new(Revision::V3, 0x3f0, 0x400 | (1 << 24));
    let aic = Aic::probe(
        Revision::V3,
        Handle(m.clone(), Window::Core),
        0x20000,
        Handle(m.clone(), Window::Events),
        4,
    )
    .unwrap();
    m.borrow_mut().pending.push((0, 988));
    assert_eq!(aic.take(), Taken::Stranded { die: 0, irq: 988 });
    assert!(m.borrow().is_masked(0, 988));
    assert!(!aic.unmask(32 + 988), "no line reaches it to unmask it");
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
