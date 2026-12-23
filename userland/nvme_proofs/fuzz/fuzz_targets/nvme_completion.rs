// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Any bytes as what a hostile controller writes in a completion queue while
//! a command waits: the queue's size, the command's queue and id, then for
//! every read the driver makes of a slot, the entry it finds there, which the
//! controller may rewrite between reads; and how many deadline looks pass
//! before the clock runs out. The wait ends only on an entry of this pass
//! naming this command's queue and id, or at the deadline: it never takes
//! another command's completion, never moves the head off the queue, and
//! never reads past one look after its deadline.

#![no_main]

use std::cell::{Cell, RefCell};

use libfuzzer_sys::fuzz_target;
use nvme_proofs::admin::{wait_for_completion, Completion, CqCursor, DEADLINE_CHECK_SPINS};
use nvme_proofs::error::NvmeError;

fn byte(data: &mut &[u8]) -> u8 {
    let Some((b, rest)) = data.split_first() else { return 0 };
    *data = rest;
    *b
}

fn word(data: &mut &[u8]) -> u16 {
    u16::from_le_bytes([byte(data), byte(data)])
}

fuzz_target!(|data: &[u8]| {
    let mut data = data;
    let entries = u16::from(byte(&mut data) % 64) + 1;
    let (sq_id, cid) = (u16::from(byte(&mut data) % 4), word(&mut data));
    let looks = u32::from(byte(&mut data) % 4);
    let stream = RefCell::new(data);
    let last = Cell::new(None::<(Completion, bool)>);
    let (reads, checks) = (Cell::new(0u32), Cell::new(0u32));
    let mut cursor = CqCursor::new(entries);
    let phase = Cell::new(cursor.phase);
    let head = Cell::new(cursor.head);
    let got = wait_for_completion(
        &mut cursor,
        sq_id,
        cid,
        |slot| {
            assert!(slot < entries, "slot {slot} of {entries}");
            assert_eq!(slot, head.get(), "the slot read is the head");
            reads.set(reads.get() + 1);
            let s = &mut *stream.borrow_mut();
            let c = Completion {
                dw0: 0,
                dw1: 0,
                sq_head: word(s),
                sq_id: u16::from(byte(s) % 4),
                cid: if byte(s) & 1 == 0 { cid } else { word(s) },
                status: word(s),
            };
            last.set(Some((c, phase.get())));
            c
        },
        |new_head| {
            assert!(new_head < entries, "head {new_head} of {entries}");
            let wrapped = new_head == 0;
            if wrapped {
                phase.set(!phase.get());
            }
            head.set(new_head);
        },
        || {
            checks.set(checks.get() + 1);
            checks.get() > looks
        },
    );
    let bound = (looks + 1) * DEADLINE_CHECK_SPINS + 1;
    assert!(reads.get() <= bound, "{} reads past the bound {bound}", reads.get());
    match got {
        Err(NvmeError::ControllerTimeout) => assert!(checks.get() > looks),
        Ok(()) | Err(NvmeError::AdminCommandFailed) => {
            let (c, at_phase) = last.get().expect("an entry was read");
            assert_eq!(c.status & 1 != 0, at_phase, "an entry of last pass taken");
            assert_eq!((c.sq_id, c.cid), (sq_id, cid), "another command's completion taken");
            assert_eq!(got.is_ok(), c.status >> 1 == 0, "the status decides");
        }
        Err(e) => panic!("{e:?} is no answer of a wait"),
    }
});
