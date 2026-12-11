// NONOS Operating System (AGPL-3.0-or-later)
//! A model AIC for the tests of the driver, its register offsets worked out by
//! hand: the registers it holds, its mask tables and its pending events.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use crate::apple::aic_layout::Revision;

// An AIC3 with 64-interrupt tables, by hand: IRQ_CFG at 0x10000, one word an
// interrupt (0x100), then SW_SET, SW_CLR, MASK_SET, MASK_CLR and HW_STATE,
// two words each.
pub(crate) const V3_SW_CLR: u32 = 0x10108;
pub(crate) const V3_MASK_SET: u32 = 0x10110;
pub(crate) const V3_MASK_CLR: u32 = 0x10118;
pub(crate) const V3_DIE_STRIDE: u32 = 0x128;
pub(crate) const V3_END_TWO_DIES: u32 = 0x10000 + 2 * V3_DIE_STRIDE;
// AIC1 with its fixed 0x400-interrupt tables from TARGET_CPU at 0x3000.
pub(crate) const V1_SW_CLR: u32 = 0x4080;
const V1_MASK_SET: u32 = 0x4100;
const V1_MASK_CLR: u32 = 0x4180;
pub(crate) const V1_TARGET: u32 = 0x3000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Window {
    Core,
    Events,
}

pub(crate) struct Model {
    pub(crate) regs: BTreeMap<u32, u32>,
    pub(crate) mask_set: u32,
    pub(crate) mask_clr: u32,
    pub(crate) stride: u32,
    pub(crate) table_bytes: u32,
    pub(crate) event_window: Window,
    pub(crate) event_offset: u32,
    pub(crate) masked: BTreeMap<(u32, u32), bool>,
    pub(crate) pending: Vec<(u32, u32)>,
    pub(crate) raw: VecDeque<u32>,
    pub(crate) writes: Vec<(u32, u32)>,
}

impl Model {
    pub(crate) fn new(rev: Revision, info1: u32, info3: u32) -> Rc<RefCell<Model>> {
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
    pub(crate) fn mask_bits(&self, table: u32, off: u32, value: u32) -> Option<Vec<(u32, u32)>> {
        let rel = off.checked_sub(table)?;
        let (die, within) =
            if self.stride == 0 { (0, rel) } else { (rel / self.stride, rel % self.stride) };
        if within >= self.table_bytes {
            return None;
        }
        Some((0..32).filter(|b| value & (1 << b) != 0).map(|b| (die, 8 * within + b)).collect())
    }

    pub(crate) fn is_masked(&self, die: u32, irq: u32) -> bool {
        *self.masked.get(&(die, irq)).unwrap_or(&false)
    }
}
