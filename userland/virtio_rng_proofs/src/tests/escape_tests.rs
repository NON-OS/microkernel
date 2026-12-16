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

//! The out-of-map DMA probe: the address it posts lies below every IOVA the
//! broker places a grant at, the descriptor names that address and not the
//! buffer, and the queue stays stalled so no later fill reads the buffer.

#[path = "../../../../src/hardware/broker/confine/iova_space.rs"]
mod iova_space;

use super::ring::{Ring, BUF_PHYS};
use crate::constants::{ENTROPY_BUF_LEN, VRING_DESC_F_WRITE};
use crate::queue::escape::ESCAPE_IOVA;
use crate::queue::Fault;

#[test]
fn the_probe_address_is_outside_every_grant_the_broker_can_place() {
    let len = ENTROPY_BUF_LEN as u64;
    assert_eq!(ESCAPE_IOVA % 4096, 0);
    const { assert!(ESCAPE_IOVA != 0, "page zero would read as a null address") };
    assert!(ESCAPE_IOVA + len <= iova_space::IOVA_BASE);
    let (first, next) = iova_space::place(0, len).expect("a first grant is placed");
    assert!(first >= ESCAPE_IOVA + len, "a grant at {first:#x} covers the probe");
    let back = iova_space::after_give_back(next, first, len);
    let (again, _) = iova_space::place(back, len).expect("a grant is placed again");
    assert!(again >= ESCAPE_IOVA + len, "a grant given back and placed again covers the probe");
    assert!(!iova_space::touches_interrupt_window(ESCAPE_IOVA, len));
}

#[test]
fn the_descriptor_names_the_probe_address_and_the_queue_stalls() {
    let ring = Ring::new();
    let mut q = ring.queue();
    q.post_outside(ESCAPE_IOVA).expect("nothing in flight");
    let addr = ring.region.wrote32(0) as u64 | (ring.region.wrote32(4) as u64) << 32;
    assert_eq!(addr, ESCAPE_IOVA);
    assert_ne!(addr, BUF_PHYS);
    assert_eq!(ring.region.wrote16(12), VRING_DESC_F_WRITE);
    assert_eq!(ring.avail(None), 1, "the request is published");
    assert!(q.stalled(), "only a reset makes the queue usable again");
    assert_eq!(q.post(), Err(Fault::Stalled));
}

#[test]
fn a_device_that_completes_the_probe_is_never_read() {
    let ring = Ring::new();
    let mut q = ring.queue();
    q.post_outside(ESCAPE_IOVA).expect("posted");
    ring.answer(0x5A);
    // The completion is still reported, so the probe can name the escape;
    // the stall keeps any later post off the queue.
    assert!(matches!(q.completion(), Some(Ok(_))));
    assert_eq!(q.post(), Err(Fault::Stalled));
}
