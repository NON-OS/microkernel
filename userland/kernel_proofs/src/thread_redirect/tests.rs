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

//! Each refusal of the ops of MkThreadRedirect, and the order they are asked in:
//! a wide id, no thread or those of another process, the caller itself, a guest, no
//! handler, then a context still being handled.

use super::decide::{handler, op, redirect, Op, Refusal, Target};

const MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
const OURS: Target = Target { group: Some(10), is_guest: false, pending: false };

#[test]
fn three_ops_and_nothing_else() {
    assert_eq!((op(0), op(1), op(2)), (Some(Op::Set), Some(Op::Redirect), Some(Op::Resume)));
    for w in [3, 4, 255, u64::MAX] {
        assert_eq!(op(w), None, "{w}");
    }
}

#[test]
fn a_handler_is_a_user_half_address_or_zero() {
    assert_eq!(handler(0, MAX), Ok(0), "0 clears it");
    assert_eq!(handler(0x40_1000, MAX), Ok(0x40_1000));
    assert_eq!(handler(MAX, MAX), Ok(MAX));
    assert_eq!(handler(MAX + 1, MAX), Err(Refusal::Invalid));
    assert_eq!(handler(u64::MAX, MAX), Err(Refusal::Invalid), "a kernel address");
}

#[test]
fn a_thread_of_ones_own_process_with_a_handler_is_marked() {
    assert_eq!(redirect(11, 10, 10, 0x40_1000, OURS), Ok(11));
}

#[test]
fn each_refusal_is_its_own() {
    let h = 0x40_1000;
    assert_eq!(redirect(1 << 32, 10, 10, h, OURS), Err(Refusal::Invalid), "wider than 32 bits");
    let none = Target { group: None, ..OURS };
    assert_eq!(redirect(11, 10, 10, h, none), Err(Refusal::NoThread), "no such thread");
    let theirs = Target { group: Some(20), ..OURS };
    assert_eq!(redirect(21, 10, 10, h, theirs), Err(Refusal::NoThread), "another process's");
    assert_eq!(redirect(10, 10, 10, h, OURS), Err(Refusal::Invalid), "the caller itself");
    let guest = Target { is_guest: true, ..OURS };
    assert_eq!(redirect(11, 10, 10, h, guest), Err(Refusal::Guest));
    assert_eq!(redirect(11, 10, 10, 0, OURS), Err(Refusal::Invalid), "no handler set");
    let busy = Target { pending: true, ..OURS };
    assert_eq!(redirect(11, 10, 10, h, busy), Err(Refusal::Busy), "a context still held");
}

#[test]
fn the_order_is_width_thread_self_guest_handler_pending() {
    let all = Target { group: Some(20), is_guest: true, pending: true };
    assert_eq!(redirect(1 << 40, 10, 10, 0, all), Err(Refusal::Invalid), "width first");
    assert_eq!(redirect(10, 10, 10, 0, all), Err(Refusal::NoThread), "then the thread");
    let ours_all = Target { group: Some(10), ..all };
    assert_eq!(redirect(10, 10, 10, 0, ours_all), Err(Refusal::Invalid), "then the caller");
    assert_eq!(redirect(11, 10, 10, 0, ours_all), Err(Refusal::Guest), "then a guest");
    let native = Target { is_guest: false, ..ours_all };
    assert_eq!(redirect(11, 10, 10, 0, native), Err(Refusal::Invalid), "then the handler");
    assert_eq!(redirect(11, 10, 10, 1, native), Err(Refusal::Busy), "then a held context");
}
