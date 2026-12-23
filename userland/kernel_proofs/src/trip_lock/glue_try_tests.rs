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

//! The trip lock's one way in without waiting, `try_now`, pinned whole: the
//! rows tried and never waited for, nothing done unless no one is inside,
//! and the rows held across the closure so no guard is granted under it.
//! The wipes zero the volume key through it while another CPU may run, and
//! past it, whoever is inside, once none does.

use crate::proofs::proofs_8::transport_takeover::text::{code, tail};

const GUARD: &str = include_str!("../../../../src/services/lifecycle/trip_guard.rs");
const STATE: &str = include_str!("../../../../src/fs/blockfs_volume/state.rs");

#[test]
fn g7_try_now_tries_the_rows_and_acts_only_with_no_one_inside() {
    let try_now = concat!(
        "pub fn try_now<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {",
        " let rows = self.rows.try_lock()?; if !rows.free() { return None; }",
        " Some(f(unsafe { &mut *self.data.get() })) } }",
    );
    let from = tail(GUARD, "pub fn try_now<R>(");
    assert_eq!(&from[..code(try_now).len()], code(try_now));
}

#[test]
fn the_volume_key_goes_whoever_holds_it_once_alone_and_else_through_try_now() {
    let wipe = concat!(
        "pub(crate) fn wipe_key_now() -> bool {",
        " if crate::smp::last_cpu() { unsafe { VOLUME.erase() }; return true; }",
        " VOLUME.try_now(|v| v.iter_mut().for_each(|s| secure_zero_slice(&mut s.key)))",
        ".is_some() }",
    );
    let from = tail(STATE, "pub(crate) fn wipe_key_now(");
    assert_eq!(&from[..code(wipe).len()], code(wipe));
}

#[test]
fn erase_zeroes_every_byte_and_asks_no_one() {
    let erase = concat!(
        "pub(crate) unsafe fn erase(&self) { let data = self.data.get().cast::<u8>();",
        " for i in 0..core::mem::size_of::<T>() {",
        " unsafe { core::ptr::write_volatile(data.add(i), 0) }; } }",
    );
    let from = tail(GUARD, "pub(crate) unsafe fn erase(");
    assert_eq!(&from[..code(erase).len()], code(erase));
}
