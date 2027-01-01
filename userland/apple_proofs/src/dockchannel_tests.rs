// NONOS Operating System (AGPL-3.0-or-later)
//! A DockChannel against a model of its two FIFOs: bytes go out in order,
//! words through TX32 and the rest through TX8, never more than the FIFO
//! has room for; bytes come in in order, a lone byte from bits 15:8 of RX8,
//! never more than it holds or the buffer takes; counts past the FIFO
//! size are not believed, nor bits above them; and an empty FIFO arms its threshold.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

use crate::apple::dockchannel::*;

#[derive(Default)]
struct Model {
    out: RefCell<Vec<u8>>,
    room: RefCell<u32>,
    inbound: RefCell<VecDeque<u8>>,
    /// What RX_COUNT says, when it lies.
    count: RefCell<Option<u32>>,
    config: RefCell<HashMap<ChanReg, u32>>,
}

impl ChannelRegs for &Model {
    fn read32(&self, r: ChanReg) -> u32 {
        let mut q = self.inbound.borrow_mut();
        match r {
            DATA_TX_FREE => *self.room.borrow(),
            DATA_RX_COUNT => self.count.borrow().unwrap_or(q.len() as u32),
            DATA_RX32 => u32::from_le_bytes([0; 4].map(|_| q.pop_front().unwrap_or(0))),
            DATA_RX8 => u32::from(q.pop_front().unwrap_or(0)) << 8 | 0xff,
            _ => panic!("read {r:?}"),
        }
    }
    fn write32(&self, r: ChanReg, v: u32) {
        match r {
            DATA_TX32 => {
                assert!(*self.room.borrow() >= 4, "a word past the room");
                *self.room.borrow_mut() -= 4;
                self.out.borrow_mut().extend(v.to_le_bytes());
            }
            CONFIG_TX_THRESH | CONFIG_RX_THRESH => drop(self.config.borrow_mut().insert(r, v)),
            _ => panic!("write32 {r:?}"),
        }
    }
    fn write8(&self, r: ChanReg, v: u8) {
        assert_eq!(r, DATA_TX8);
        assert!(*self.room.borrow() >= 1, "a byte past the room");
        *self.room.borrow_mut() -= 1;
        self.out.borrow_mut().push(v);
    }
}

#[test]
fn bytes_go_out_in_order_and_never_past_the_room() {
    let m = Model::default();
    let c = Channel::new(&m, 0x80).unwrap();
    let msg: Vec<u8> = (0..23).collect();
    *m.room.borrow_mut() = 10;
    assert_eq!(c.send(&msg), 10);
    *m.room.borrow_mut() = 0x800;
    assert_eq!(c.send(&msg[10..]), 13);
    assert_eq!(*m.out.borrow(), msg);
    assert_eq!(c.send(&msg), 23, "never more than the FIFO's size");
    assert!(Channel::new(&m, 0).is_none());
}

#[test]
fn bits_above_a_count_are_not_read_as_bytes() {
    let m = Model::default();
    let c = Channel::new(&m, 0x800).unwrap();
    *m.room.borrow_mut() = 0x1000;
    assert_eq!(c.send(&[1; 4]), 0, "twelve bits of it are 0: no room");
    assert_eq!(m.config.borrow()[&CONFIG_TX_THRESH], 4);
    *m.room.borrow_mut() = 0xffff_f003;
    assert_eq!(c.send(&[1; 4]), 3);
    m.inbound.borrow_mut().extend([7; 8]);
    for (count, came) in [(0x1_0000, 0), (0xffff_0002, 2), (0x1003, 4)] {
        *m.count.borrow_mut() = Some(count);
        assert_eq!(c.recv(&mut [0; 4]), came, "{count:#x}");
    }
}

#[test]
fn an_empty_fifo_arms_its_threshold() {
    let m = Model::default();
    let c = Channel::new(&m, 0x80).unwrap();
    assert_eq!(c.send(&[1; 200]), 0);
    assert_eq!(c.recv(&mut [0; 7]), 0);
    let cfg = m.config.borrow();
    assert_eq!((cfg[&CONFIG_TX_THRESH], cfg[&CONFIG_RX_THRESH]), (0x40, 7));
}

#[test]
fn nothing_is_armed_when_bytes_moved_or_none_were_asked_for() {
    let m = Model::default();
    let c = Channel::new(&m, 0x80).unwrap();
    assert_eq!((c.send(&[]), c.recv(&mut [])), (0, 0));
    *m.room.borrow_mut() = 1;
    m.inbound.borrow_mut().push_back(9);
    assert_eq!((c.send(&[1, 2]), c.recv(&mut [0; 2])), (1, 1));
    assert!(m.config.borrow().is_empty(), "{:?}", m.config.borrow());
}

#[test]
fn bytes_come_in_in_order_bounded_by_the_count_the_fifo_and_the_buffer() {
    let m = Model::default();
    let c = Channel::new(&m, 8).unwrap();
    m.inbound.borrow_mut().extend(1..=11u8);
    let mut buf = [0u8; 16];
    assert_eq!(c.recv(&mut buf), 8, "no more than the FIFO holds");
    assert_eq!(buf[..8], [1, 2, 3, 4, 5, 6, 7, 8]);
    let mut small = [0u8; 2];
    assert_eq!(c.recv(&mut small), 2);
    assert_eq!(small, [9, 10]);
    *m.count.borrow_mut() = Some(u32::MAX);
    let mut one = [0u8; 1];
    assert_eq!(c.recv(&mut one), 1, "a count past the FIFO is not believed");
    assert_eq!(one, [11]);
}
