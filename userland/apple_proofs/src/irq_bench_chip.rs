// NONOS Operating System (AGPL-3.0-or-later)
//! An AIC3 the size of that of an M5 as a register file: the mask bits, and
//! the devices holding their interrupt up until they are serviced.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::apple::aic::Regs;

// 0x1000 interrupts a table, by hand: IRQ_CFG at 0x10000 for 0x4000, SW_SET and
// SW_CLR for 0x200 each, then MASK_SET, MASK_CLR and HW_STATE.
const MASK_SET: u32 = 0x14400;
const MASK_CLR: u32 = 0x14600;
const TABLE: u32 = 0x200;
pub const CORE_SIZE: u64 = 0x14a00;
const NR_IRQ: u32 = 1615;

pub struct Chip {
    pub open: BTreeSet<u32>,
    pub raised: BTreeSet<u32>,
}

pub static CHIP: Mutex<Chip> = Mutex::new(Chip { open: BTreeSet::new(), raised: BTreeSet::new() });

#[derive(Clone, Copy)]
pub enum Window {
    Core,
    Events,
}

impl Regs for Window {
    fn read(&self, offset: u32) -> u32 {
        let mut chip = CHIP.lock().unwrap();
        match (self, offset) {
            (Window::Core, 0x4) => NR_IRQ,
            (Window::Core, 0xc) => 0x1000 | (1 << 24),
            (Window::Events, 0) => {
                // The read masks what it names; a level stays up.
                let next = chip.raised.intersection(&chip.open).next().copied();
                next.map_or(0, |irq| {
                    chip.open.remove(&irq);
                    (1 << 16) | irq
                })
            }
            _ => panic!("nothing reads {offset:#x}"),
        }
    }

    fn write(&self, offset: u32, value: u32) {
        assert!(matches!(self, Window::Core), "the event window is never written");
        let mut chip = CHIP.lock().unwrap();
        let bits = |table: u32| {
            (0..32).filter(|b| value >> b & 1 != 0).map(move |b| 8 * (offset - table) + b)
        };
        if (MASK_SET..MASK_SET + TABLE).contains(&offset) {
            bits(MASK_SET).for_each(|irq| _ = chip.open.remove(&irq));
        } else if (MASK_CLR..MASK_CLR + TABLE).contains(&offset) {
            bits(MASK_CLR).for_each(|irq| _ = chip.open.insert(irq));
        } else {
            panic!("nothing writes {offset:#x}");
        }
    }
}
