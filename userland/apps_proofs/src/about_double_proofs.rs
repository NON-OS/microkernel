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

//! The Proofs window on a boot where everything held (`boots`), through the
//! judge that ships. Nothing here asks a kernel or a TPM.

#[path = "../../capsule_about/src/about/data/proofs/census/mod.rs"]
pub mod census;
#[path = "../../capsule_about/src/about/data/proofs/evidence.rs"]
pub mod evidence;
#[path = "../../capsule_about/src/about/data/proofs/firmware.rs"]
pub mod firmware;
#[path = "../../capsule_about/src/about/data/proofs/judge/mod.rs"]
pub mod judge;
#[path = "../../capsule_about/src/about/data/proofs/live/mod.rs"]
pub mod live;
#[path = "../../capsule_about/src/about/data/proofs/words/mod.rs"]
pub mod words;

use alloc::string::String;
use alloc::vec::Vec;
use std::cell::{Cell, RefCell};

use super::boots;
use judge::facts::Facts;
use judge::signed::Signed;
use judge::Board;

/// The boot, a second older each time it is read.
pub fn sample() -> Facts {
    let now = NOW.with(|n| n.replace(n.get() + 1_000) + 1_000);
    Facts { now_ms: Some(now), ..boots::good() }
}

/// Lets `ms` pass.
pub fn pass(ms: u64) {
    NOW.with(|n| n.set(n.get() + ms));
}

pub fn board(f: &Facts, signed: &Signed) -> Board {
    boots::judged(f, signed)
}

thread_local! {
    /// The answer on its way, and what the next question will be answered.
    static OUT: RefCell<Option<Signed>> = const { RefCell::new(None) };
    static NEXT: RefCell<Option<Signed>> = const { RefCell::new(None) };
    static SEATED: Cell<bool> = const { Cell::new(true) };
    static NOW: Cell<u64> = const { Cell::new(boots::NOW) };
}

/// What the TPM of this thread answers from now on; the good document
/// without it.
pub fn will_answer(s: Signed) {
    NEXT.with(|n| *n.borrow_mut() = Some(s));
}

/// Whether a worker can be started.
pub fn seat(free: bool) {
    SEATED.with(|s| s.set(free));
}

pub fn send() -> bool {
    if !SEATED.with(Cell::get) {
        return false;
    }
    let s = NEXT.with(|n| n.borrow().clone()).unwrap_or_else(boots::signed);
    OUT.with(|o| *o.borrow_mut() = Some(s));
    true
}

pub fn answer() -> Option<Signed> {
    OUT.with(|o| o.borrow_mut().take())
}

pub fn clock() -> String {
    String::from("10:00:00")
}

thread_local! {
    /// What the kernel serves Check it yourself: by default nothing, as to
    /// a window without DeviceEnum.
    static SERVED: RefCell<Result<Vec<live::Inputs>, live::Missing>> =
        const { RefCell::new(Err(live::Missing::Authority)) };
}

/// What the kernel of this thread serves Check it yourself from now on.
pub fn will_serve(r: Result<Vec<live::Inputs>, live::Missing>) {
    SERVED.with(|s| *s.borrow_mut() = r);
}

pub fn live_inputs(_f: &Facts) -> Result<Vec<live::Inputs>, live::Missing> {
    SERVED.with(|s| s.borrow().clone())
}

/// The uptime clock: the boot's own, so a check reads a steady time.
pub fn uptime_ms() -> Option<u64> {
    Some(NOW.with(Cell::get))
}
