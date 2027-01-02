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
use super::super::mtp_kept::Kept;
use super::super::mtp_range::Window;
use super::super::mtp_state::{Off, Reached};
use super::super::mtp_why;
use super::described::described;
use crate::arch::aarch64::iommu::dart::backend;
use crate::arch::aarch64::iommu::dart::unit_types::Fault;
use crate::sys::serial::Line;

static STATE: Mutex<Kept> = Mutex::new(Kept::EMPTY);

pub(super) fn reached(r: Reached) {
    STATE.lock().reached(r);
}

pub(super) fn off(why: Off) {
    STATE.lock().off(why);
}

/// Why the keyboard is not enabled; None once it is.
pub fn keyboard_waits_for() -> Option<&'static str> {
    STATE.lock().waits_for()
}

/// Say the first fault read from its DART before the keyboard is up, and the
/// first after.
pub(super) fn look_at_dart() {
    if !STATE.lock().wants_fault() {
        return;
    }
    let found = recorded();
    if STATE.lock().looked(found.map(|(_, why)| why)) {
        say_fault(found);
    }
}

/// Say the fault its DART holds as MTP is taken down, whatever was told
/// before: it may be why. Whether a DART that stopped more than one thing
/// holds the first or the last is not known.
pub(super) fn look_at_end() {
    let found = recorded();
    STATE.lock().looked(found.map(|(_, why)| why));
    say_fault(found);
}

/// The fault its DART holds, which reading clears, and what it says.
fn recorded() -> Option<(Fault, Off)> {
    let Some(Ok(Some(mtp))) = described() else { return None };
    backend::fault(mtp.dart).map(|f| (f, mtp_why::fault(f, mtp.stream)))
}

/// The address tells its firmware from a buffer, and no report is in it.
fn say_fault(found: Option<(Fault, Off)>) {
    let Some((f, _)) = found else { return };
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
