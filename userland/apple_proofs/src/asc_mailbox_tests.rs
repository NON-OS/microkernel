// NONOS Operating System (AGPL-3.0-or-later)
//! The ASC mailbox against a model of its two FIFOs: a message is posted
//! only while the FIFO toward the coprocessor has room, its first word
//! written before the second that posts it, after the barrier; a message
//! is read only while the FIFO from the coprocessor holds one, first word
//! first; and two words that are no message are read and set aside.

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::apple::asc_mailbox::*;
use crate::apple::rtkit::Message;

/// Two FIFOs of `depth`; RECV1 pops, as SEND1 posts.
pub struct Model {
    pub depth: usize,
    pub to_iop: RefCell<VecDeque<(u64, u64)>>,
    pub to_ap: RefCell<VecDeque<(u64, u64)>>,
    pub first: RefCell<Option<u64>>,
    pub ops: RefCell<Vec<&'static str>>,
}

impl Model {
    pub fn new(depth: usize) -> Self {
        let q = || RefCell::new(VecDeque::new());
        Model { depth, to_iop: q(), to_ap: q(), first: RefCell::new(None), ops: RefCell::default() }
    }
}

impl AscRegs for &Model {
    fn read32(&self, offset: AscReg) -> u32 {
        match offset {
            A2I_CONTROL if self.to_iop.borrow().len() >= self.depth => CONTROL_FULL,
            I2A_CONTROL if self.to_ap.borrow().is_empty() => CONTROL_EMPTY,
            A2I_CONTROL | I2A_CONTROL => 0,
            _ => panic!("read32 at {offset:?}"),
        }
    }

    fn read64(&self, offset: AscReg) -> u64 {
        self.ops.borrow_mut().push(if offset == I2A_RECV0 { "recv0" } else { "recv1" });
        let mut q = self.to_ap.borrow_mut();
        match offset {
            I2A_RECV0 => q.front().expect("RECV0 read while empty").0,
            I2A_RECV1 => q.pop_front().expect("RECV1 read while empty").1,
            _ => panic!("read64 at {offset:?}"),
        }
    }

    fn write64(&self, offset: AscReg, value: u64) {
        match offset {
            A2I_SEND0 => {
                self.ops.borrow_mut().push("send0");
                *self.first.borrow_mut() = Some(value);
            }
            A2I_SEND1 => {
                self.ops.borrow_mut().push("send1");
                let first = self.first.borrow_mut().take().expect("SEND1 before SEND0");
                self.to_iop.borrow_mut().push_back((first, value));
            }
            _ => panic!("write64 at {offset:?}"),
        }
    }

    fn barrier(&self) {
        self.ops.borrow_mut().push("barrier");
    }
}

#[test]
fn a_message_is_posted_by_its_second_word_after_the_barrier() {
    let model = Model::new(4);
    let mbox = Mailbox::new(&model);
    let m = Message { endpoint: 0x20, payload: 0x0123_4567_89ab_cdef };
    assert_eq!(mbox.send(m), Ok(()));
    assert_eq!(*model.ops.borrow(), ["barrier", "send0", "send1"]);
    assert_eq!(model.to_iop.borrow().front(), Some(&(m.payload, 0x20)));
}

#[test]
fn a_full_fifo_is_written_nothing() {
    let model = Model::new(2);
    let mbox = Mailbox::new(&model);
    let m = Message { endpoint: 1, payload: 7 };
    assert_eq!((mbox.send(m), mbox.send(m)), (Ok(()), Ok(())));
    assert_eq!(mbox.send(m), Err(Full));
    assert_eq!(model.to_iop.borrow().len(), 2);
    assert_eq!(model.ops.borrow().iter().filter(|&&o| o == "send0").count(), 2);
}

#[test]
fn messages_are_read_in_order_first_word_first_and_only_while_there() {
    let model = Model::new(4);
    let mbox = Mailbox::new(&model);
    assert_eq!(mbox.recv(), None);
    assert!(model.ops.borrow().is_empty(), "nothing read from an empty FIFO");
    model.to_ap.borrow_mut().extend([(5, 0x2), (6, 0xffff_ff00_0000_0020), (7, 0x100)]);
    assert_eq!(mbox.recv(), Some(Received::Message(Message { endpoint: 2, payload: 5 })));
    assert_eq!(*model.ops.borrow(), ["recv0", "recv1"]);
    // Bits above the 32-bit message field are not those of the endpoint.
    assert_eq!(mbox.recv(), Some(Received::Message(Message { endpoint: 0x20, payload: 6 })));
    assert_eq!(mbox.recv(), Some(Received::NotAMessage { payload: 7, second: 0x100 }));
    assert_eq!(mbox.recv(), None);
}

#[test]
fn the_registers_used_all_lie_in_the_window_the_window_is_held_to() {
    let regs = [(A2I_CONTROL, 4), (I2A_CONTROL, 4), (A2I_SEND0, 8), (A2I_SEND1, 8)];
    for (r, width) in regs.into_iter().chain([(I2A_RECV0, 8), (I2A_RECV1, 8)]) {
        assert!(r.offset() + width <= WINDOW_LEN && r.offset() % width == 0, "{r:?}");
    }
    assert_eq!(WINDOW_LEN, 0x840);
}
