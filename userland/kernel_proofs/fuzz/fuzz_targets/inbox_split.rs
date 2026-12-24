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

//! Any queue, of any count and any room, with any message to put back
//! first, through put_first of src/ipc/nonos_inbox/take/first.rs as it
//! ships: what the queue took is the message first and then every one that
//! was behind it, in order, and every one it refused was handed to be
//! zeroed, so none is dropped unseen.

#![no_main]

use libfuzzer_sys::fuzz_target;
use std::cell::RefCell;
use std::collections::VecDeque;

#[path = "../../../../src/ipc/nonos_inbox/take/first.rs"]
mod first;

fuzz_target!(|data: &[u8]| {
    let Some((&shape, rest)) = data.split_first() else {
        return;
    };
    let behind = rest.len().min(256);
    let cap = behind + usize::from(shape % 3);
    let first_id = u32::MAX;
    let q = RefCell::new((0..behind as u32).collect::<VecDeque<u32>>());
    let lost = RefCell::new(Vec::new());
    first::put_first(
        behind,
        first_id,
        || q.borrow_mut().pop_front(),
        |m| {
            let mut q = q.borrow_mut();
            if q.len() >= cap {
                return Err(m);
            }
            q.push_back(m);
            Ok(())
        },
        |m| lost.borrow_mut().push(m),
    );
    let q: Vec<u32> = q.into_inner().into();
    let lost = lost.into_inner();
    let mut want: Vec<u32> = (0..behind as u32).collect();
    if cap > behind {
        want.insert(0, first_id);
        assert!(lost.is_empty(), "a queue with room refused {lost:?}");
    } else {
        assert_eq!(lost, vec![first_id], "a full queue refused other than the message put back");
    }
    assert_eq!(q, want, "the order after the put back");
});
