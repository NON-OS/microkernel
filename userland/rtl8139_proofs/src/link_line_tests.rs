// NONOS Operating System (AGPL-3.0-or-later)
//! The console on a cable that comes and goes: net_core asks every second,
//! and the first answer and each change are said once, naming the card. A
//! media status register that does not read says nothing of the link.

use std::rc::Rc;

use nonos_libc::{attach, line_up_requests, logged, replies, Port};

use crate::constants::regs::{MSR_LINK_BAD, REG_MSR};
use crate::part::{driver_over, part_with, Model};
use crate::protocol::{Request, HDR_LEN};
use crate::server::handlers::link_status::handle;
use crate::setup::Driver;

const UP: &str = "rtl8139: link up\n";
const DOWN: &str = "rtl8139: link down: the cable is out, or nothing answers at its other end\n";

/// One OP_LINK_STATUS through the shipping handler: the status, the byte
/// it answers, and the console lines it wrote.
fn ask(d: &mut Driver) -> (i32, Option<u8>, Vec<String>) {
    line_up_requests(&[]);
    let before = logged().len();
    let req = Request { op: 2, flags: 0, request_id: 5, payload_len: 0 };
    let mut tx = vec![0u8; 256];
    handle(7, d, &req, &mut tx);
    let reply = replies().pop().expect("a reply").1;
    let status = i32::from_le_bytes(reply[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"));
    (status, reply.get(HDR_LEN + 4).copied(), logged()[before..].to_vec())
}

#[test]
fn each_change_of_the_link_is_said_once() {
    let (_part, _) = part_with(false, None);
    let mut d = driver_over(0);
    assert_eq!(ask(&mut d), (0, Some(1), vec![UP.into()]), "the first answer");
    assert_eq!(ask(&mut d), (0, Some(1), vec![]), "the same, unsaid");
    d.pio.w8(REG_MSR, MSR_LINK_BAD).expect("the part takes it");
    assert_eq!(ask(&mut d), (0, Some(0), vec![DOWN.into()]), "the cable out");
    assert_eq!(ask(&mut d), (0, Some(0), vec![]));
    d.pio.w8(REG_MSR, 0).expect("the part takes it");
    assert_eq!(ask(&mut d), (0, Some(1), vec![UP.into()]), "back in");
}

/// The part, its media status register not answering.
struct NoMsr(Model);

impl Port for NoMsr {
    fn read(&mut self, offset: u16, width: u8) -> Option<u32> {
        (offset != REG_MSR).then(|| self.0.read(offset, width)).flatten()
    }

    fn write(&mut self, offset: u16, width: u8, value: u32) -> bool {
        self.0.write(offset, width, value)
    }
}

#[test]
fn a_status_register_that_does_not_read_says_nothing_of_the_link() {
    let part = Model { regs: [0; 256], stuck_in_reset: false, refuse: None, resets: Rc::default() };
    let _port = attach(Box::new(NoMsr(part)));
    let mut d = driver_over(0);
    let (status, _, said) = ask(&mut d);
    assert_eq!((status, said), (-5, vec![]), "refused, and nothing said");
}
