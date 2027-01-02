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
use super::super::mtp_state_words::words_of;
use super::super::mtp_why;
use super::described::described;
use crate::arch::aarch64::iommu::dart::backend;
use crate::sys::serial::Line;

static STATE: Mutex<(Reached, Option<Off>)> = Mutex::new((Reached::Nothing, None));

/// What the first fault of its DART says.
static STOPPED: Mutex<Option<Off>> = Mutex::new(None);

pub(super) fn reached(r: Reached) {
    STATE.lock().0 = r;
}

pub(super) fn off(why: Off) {
    STATE.lock().1 = Some(why);
}

/// Why the keyboard is not enabled; None once it is.
pub fn keyboard_waits_for() -> Option<&'static str> {
    let (reached, off) = *STATE.lock();
    words_of(reached, off, *STOPPED.lock())
}

/// Keep and say the first fault its DART records while the keyboard is not
/// up: the address tells its firmware from a buffer, and no report is in it.
pub(super) fn look_at_dart() {
    let Some(Ok(Some(mtp))) = described() else { return };
    if STOPPED.lock().is_some() || keyboard_waits_for().is_none() {
        return;
    }
    let Some(f) = backend::fault(mtp.dart) else { return };
    *STOPPED.lock() = Some(mtp_why::fault(f, mtp.stream));
    let mut l = Line::new();
    l.str(b"[MTP] its DART stopped stream ").dec(u64::from(f.stream));
    l.str(b" code=").hex(u64::from(f.code)).str(b" address=").hex(f.iova).end();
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
