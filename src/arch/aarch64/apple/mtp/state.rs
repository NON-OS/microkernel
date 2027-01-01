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

//! The state of MTP (mtp_state.rs) kept for who asks: written by the one step
//! that runs at a time (service.rs), read by the boot census.

use spin::Mutex;

use super::super::asc_cpu::Words;
use super::super::mtp_range::Window;
use super::super::mtp_state::{Off, Reached};
use super::super::mtp_state_words::words;
use crate::sys::serial::Line;

static STATE: Mutex<(Reached, Option<Off>)> = Mutex::new((Reached::Nothing, None));

pub(super) fn reached(r: Reached) {
    STATE.lock().0 = r;
}

pub(super) fn off(why: Off) {
    STATE.lock().1 = Some(why);
}

/// Why the keyboard is not enabled; None once it is.
pub fn keyboard_waits_for() -> Option<&'static str> {
    let (reached, off) = *STATE.lock();
    words(reached, off)
}

/// The control and status words of its CPU, as they were found and as they
/// stood when MTP was given up.
pub(super) fn say_cpu(found: Words, left: Words) {
    let mut l = Line::new();
    for (name, w) in [(&b"[MTP] cpu found"[..], found), (b", given up", left)] {
        l.str(name).str(b" control=").hex(u64::from(w.control));
        l.str(b" status=").hex(u64::from(w.status));
    }
    l.end();
}

/// The power states MTP last reported in its start, before the step that
/// ended it. Not known is which values its firmware sends.
pub(super) fn say_power(iop: u16, ap: u16) {
    let mut l = Line::new();
    l.str(b"[MTP] power iop=").hex(u64::from(iop)).str(b" ap=").hex(u64::from(ap)).end();
}

/// The device addresses its buffers come from, and why those.
pub(super) fn say_range(window: Window) {
    let (start, end) = window.bounds();
    let mut l = Line::new();
    l.str(b"[MTP] device addresses ").hex(start).str(b" to ").hex(end);
    l.str(b", ").str(window.words().as_bytes()).end();
}
