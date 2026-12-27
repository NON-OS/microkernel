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

//! The reach once the client refuses a device: the refused address leaves
//! it for good, and it falls back to the devices declared at the bind that
//! are left, never to an address the bind did not keep.

use crate::transaction::Reach;

const DESC: [u8; 4] = [30, 0, 0x00, 0x01];

fn declared() -> Reach {
    Reach::declared([(0x2C, 0x0001), (0x15, 0x0020), (0x10, 0x0001)])
}

/// The reach once a client wrote `write` to `addr` and read `read` back:
/// the device alone when it answered as one, else unchanged.
fn narrowed(r: Reach, addr: u8, write: &[u8], read: &[u8]) -> Reach {
    r.answered(addr, write, read).map_or(r, |d| Reach::declared([d]))
}

fn reached(r: &Reach) -> Vec<u8> {
    (0..=u8::MAX).filter(|&a| r.allows(a)).collect()
}

#[test]
fn refusing_the_narrowed_device_falls_back_to_the_others_declared() {
    let fallback = declared();
    let narrowed = narrowed(fallback, 0x2C, &[0x01, 0x00], &DESC);
    assert_eq!(reached(&narrowed), [0x2C]);
    let refused = Reach::default().with(0x2C, 0x0001);
    let widened = fallback.without(&refused);
    assert_eq!(reached(&widened), [0x10, 0x15]);
    assert_eq!(widened.desc_reg(0x15), Some(0x0020), "each keeps its own register");
}

#[test]
fn a_refused_device_never_comes_back_and_nothing_outside_the_bind_enters() {
    let fallback = declared();
    let mut refused = Reach::default();
    for a in [0x2C, 0x15, 0x10] {
        refused = refused.with(a, 0x0001);
        let r = fallback.without(&refused);
        assert!(!r.allows(a), "{a:#04x} came back");
        assert!(reached(&r).iter().all(|x| fallback.allows(*x)), "an undeclared address entered");
        let read = narrowed(r, a, &[0x01, 0x00], &DESC);
        assert!(!read.allows(a), "a read narrowed to a refused device");
    }
    assert!(reached(&fallback.without(&refused)).is_empty(), "all refused, none in reach");
}

#[test]
fn every_refusal_order_stays_inside_the_declared_set() {
    let fallback = declared();
    for seed in 0..512u32 {
        let mut refused = Reach::default();
        for i in 0..6 {
            let a = [0x2C, 0x15, 0x10, 0x00, 0x7F, 0xAC][((seed >> (i * 3)) % 6) as usize];
            refused = refused.with(a, 0x0001);
            let r = fallback.without(&refused);
            assert!(reached(&r).iter().all(|x| fallback.allows(*x) && !refused.allows(*x)));
        }
    }
}
