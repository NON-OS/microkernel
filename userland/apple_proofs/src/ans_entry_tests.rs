// NONOS Operating System (AGPL-3.0-or-later)
//! What the ANS is sent, read back from the memory of the model: each
//! submission entry has the opcode, namespace, pages and dwords of the NVMe
//! specification by plain numbers, and each TCB holds the direction, the
//! length and the pages of its command where Linux puts them.

use crate::ans_model::Dev;
use crate::ans_queue_tests::ready;
use crate::ans_read_tests::{buffer, namespace, PAGE};
use crate::apple::ans_command::Admin;
use crate::apple::ans_queue::{Queues, Rings};

/// A submission entry: opcode, tag, namespace, pages and dwords 10 to 12.
fn sqe(opcode: u8, tag: u8, nsid: u8, prp: [u64; 2], dwords: [u32; 3]) -> Vec<u8> {
    let mut b = vec![opcode, 0, tag, 0, nsid];
    b.resize(24, 0);
    b.extend(prp.into_iter().flat_map(u64::to_le_bytes));
    b.extend(dwords.into_iter().flat_map(u32::to_le_bytes));
    b.resize(64, 0);
    b
}

const AT: u64 = 0x8000_0000;
const RUN: u64 = 0x4000;

/// The entry and the TCB of one read, sent with tag 2.
fn sent(lba: u64, blocks: u64) -> (Vec<u8>, Vec<u8>) {
    let m = ready();
    m.hold.set(true);
    let n = namespace(1 << 40);
    let r = n.read(lba, buffer(blocks)).unwrap();
    m.regs.borrow_mut().insert(0xf002, AT + 3 * RUN);
    let mut q = Queues::new(Rings::at(AT));
    assert_eq!(q.submit(&Dev(&m), &n, r, 9), Ok(2));
    (m.bytes(AT + 3 * RUN + 2 * 64, 64), m.bytes(AT + 5 * RUN + 2 * 128, 128))
}

fn tcb(flags: u8, tag: u8, length: u16, prp1: u64, prp2: u64) -> Vec<u8> {
    let mut t = vec![0, flags, tag, 0];
    t.extend(length.to_le_bytes());
    t.resize(24, 0);
    t.extend(prp1.to_le_bytes());
    t.extend(prp2.to_le_bytes());
    t.resize(128, 0);
    t
}

#[test]
fn a_read_names_its_blocks_and_pages_and_no_other() {
    let (s, t) = sent(0x12_3456_789a, 1);
    assert_eq!(s, sqe(2, 2, 1, [PAGE, 0], [0x3456_789a, 0x12, 0]));
    assert_eq!(t, tcb(1, 2, 0, PAGE, 0), "from the device");
    let (s, t) = sent(0x7f, 2);
    assert_eq!(s, sqe(2, 2, 1, [PAGE, PAGE + 4096], [0x7f, 0, 1]));
    assert_eq!(t, tcb(1, 2, 1, PAGE, PAGE + 4096));
}

#[test]
fn the_admin_commands_are_the_three_of_a_start() {
    let want = [
        (Admin::IdentifyOne { to: PAGE }, 6, 1, [0; 3], 1),
        (Admin::CreateIoCq { ring: PAGE }, 5, 0, [0x3f_0001, 3, 0], 2),
        (Admin::CreateIoSq { ring: PAGE }, 1, 0, [0x3f_0001, 0x1_0001, 0], 2),
    ];
    for (admin, opcode, nsid, dwords, flags) in want {
        let m = ready();
        m.regs.borrow_mut().extend([(0x28, AT), (0x30, AT + RUN), (0x28108, AT + 2 * RUN)]);
        m.regs.borrow_mut().insert(0xf001, 1);
        assert_eq!(Queues::new(Rings::at(AT)).admin(&Dev(&m), admin, 9), Ok(0));
        assert_eq!(m.bytes(AT, 64), sqe(opcode, 0, nsid, [PAGE, 0], dwords));
        assert_eq!(m.bytes(AT + 2 * RUN, 128), tcb(flags, 0, 0, PAGE, 0));
    }
}
