// NONOS Operating System (AGPL-3.0-or-later)
//! The model the windows of AIC as the driver reaches them, and the AIC1 and
//! AIC3 the tests probe over them.

use std::cell::RefCell;
use std::rc::Rc;

use crate::aic_model::{Model, Window, V3_END_TWO_DIES};
use crate::apple::aic::{Aic, Regs};
use crate::apple::aic_layout::Revision;

pub(crate) struct Handle(pub(crate) Rc<RefCell<Model>>, pub(crate) Window);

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
pub(crate) fn v3() -> (Rc<RefCell<Model>>, Aic<Handle>) {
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

pub(crate) fn v1() -> (Rc<RefCell<Model>>, Aic<Handle>) {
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
