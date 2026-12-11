// NONOS Operating System (AGPL-3.0-or-later)
//! A DockChannel over registers that answer anything: it never panics,
//! never writes outside its two windows, never puts in more bytes than
//! TX_FREE, the FIFO size or the message allow, puts them in the
//! message order, and never says it read more than RX_COUNT, the FIFO or
//! the buffer allow.

#![no_main]

use std::cell::{Cell, RefCell};

use apple_proofs::apple::dockchannel::*;
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    out: RefCell<Vec<u8>>,
    last_free: Cell<u32>,
    last_count: Cell<u32>,
}

fn inside(r: ChanReg) -> bool {
    r.offset % 4 == 0 && r.offset + 4 <= if r.data { DATA_LEN } else { CONFIG_LEN }
}

impl ChannelRegs for &Scripted<'_> {
    fn read32(&self, r: ChanReg) -> u32 {
        assert!(inside(r));
        let mut d = self.data.borrow_mut();
        let mut v = [0u8; 4];
        let k = d.len().min(4);
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        let v = u32::from_le_bytes(v);
        match r {
            DATA_TX_FREE => self.last_free.set(v),
            DATA_RX_COUNT => self.last_count.set(v),
            _ => {}
        }
        v
    }
    fn write32(&self, r: ChanReg, v: u32) {
        assert!(inside(r));
        if r == DATA_TX32 {
            self.out.borrow_mut().extend(v.to_le_bytes());
        }
    }
    fn write8(&self, r: ChanReg, v: u8) {
        assert_eq!(r, DATA_TX8);
        self.out.borrow_mut().push(v);
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_at_checked(4) else { return };
    let fifo = u32::from(u16::from_le_bytes([head[0], head[1]]));
    let len = usize::from(head[2]);
    let regs = Scripted {
        data: RefCell::new(rest),
        out: RefCell::default(),
        last_free: Cell::new(0),
        last_count: Cell::new(0),
    };
    let Some(c) = Channel::new(&regs, fifo) else { return };
    let msg: Vec<u8> = (0..len).map(|i| i as u8 ^ head[3]).collect();
    for _ in 0..8 {
        let before = regs.out.borrow().len();
        let n = c.send(&msg);
        let bound = (regs.last_free.get() as usize).min(fifo as usize).min(msg.len());
        assert!(n <= bound, "sent {n} of at most {bound}");
        assert_eq!(regs.out.borrow()[before..], msg[..n], "out of order");
        let mut buf = vec![0u8; len];
        let got = c.recv(&mut buf);
        let bound = (regs.last_count.get() as usize).min(fifo as usize).min(len);
        assert!(got <= bound, "read {got} of at most {bound}");
    }
});
