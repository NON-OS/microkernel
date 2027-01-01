// NONOS Operating System (AGPL-3.0-or-later)
//! The FIFO of a DockChannel between the pump and the model of MTP.

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::apple::dockchannel::*;

#[derive(Default)]
pub struct Fifo {
    pub inbound: RefCell<VecDeque<u8>>,
    pub out: RefCell<Vec<u8>>,
}

impl ChannelRegs for &Fifo {
    fn read32(&self, r: ChanReg) -> u32 {
        let mut q = self.inbound.borrow_mut();
        match r {
            DATA_TX_FREE => 0x800,
            DATA_RX_COUNT => q.len().min(0x800) as u32,
            DATA_RX32 => u32::from_le_bytes([0; 4].map(|_| q.pop_front().unwrap_or(0))),
            DATA_RX8 => u32::from(q.pop_front().unwrap_or(0)) << 8,
            _ => 0,
        }
    }
    fn write32(&self, r: ChanReg, v: u32) {
        if r == DATA_TX32 {
            self.out.borrow_mut().extend(v.to_le_bytes());
        }
    }
    fn write8(&self, _: ChanReg, v: u8) {
        self.out.borrow_mut().push(v);
    }
}
