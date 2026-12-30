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

//! A box frame on the run role's inbox: the paired window's file call,
//! answered by the window that owns the served endpoint alone. Nothing of
//! a file's name or content is said or logged.

use alloc::vec::Vec;
use core::cell::RefCell;

use nonos_serve_wire::boxed::{
    box_decode, box_put, BoxFrame, BOX_HEADER, E_ACCES, E_LEN, FILE_PUT, KEEP,
};

use super::boxfile::{answer_in, Fault, Files, Keeping, Puts};
use super::boxfile_vfs::GuestFiles;

struct Held(RefCell<Puts>);

// SAFETY: only the serve loop answers a box frame; a guest only traps into it.
unsafe impl Sync for Held {}

static PUTS: Held = Held(RefCell::new(Puts::new()));

/// The reply frame to `frame`; `mine` when its sender owns the endpoint.
pub(super) fn call(frame: &[u8], mine: bool) -> Vec<u8> {
    let (op, status, body) = match box_decode(frame) {
        Ok(BoxFrame { op, .. }) if !mine => (op, E_ACCES, Vec::new()),
        Ok(BoxFrame { op, status: 0, body }) => {
            let mut here = crate::linux::app::home().then(GuestFiles::here);
            let files = here.as_mut().map(|f| f as &mut dyn Files);
            let mut keeping = RunKeeping;
            let (status, body) = answer_in(files, &mut keeping, &mut PUTS.0.borrow_mut(), op, body);
            (op, status, body)
        }
        Ok(BoxFrame { op, .. }) => (op, E_LEN, Vec::new()),
        Err(_) => (said_op(frame), E_LEN, Vec::new()),
    };
    let mut out = alloc::vec![0u8; BOX_HEADER + body.len()];
    let n = box_put(&mut out, op, status, &body).unwrap_or(0);
    out.truncate(n);
    out
}

/// The kept home of this run's listing (keep/run.rs).
struct RunKeeping;

impl RunKeeping {
    fn listing() -> Result<alloc::string::String, Fault> {
        crate::linux::request::run_request().map(|(name, _)| name).ok_or(Fault)
    }
}

impl Keeping for RunKeeping {
    fn state(&mut self) -> [u8; 2] {
        crate::linux::keep::state()
    }
    fn keep(&mut self) -> Result<(), Fault> {
        crate::linux::keep::keep_on(&Self::listing()?).map_err(|()| Fault)
    }
    fn forget(&mut self) -> Result<(), Fault> {
        crate::linux::keep::forget(&Self::listing()?).map_err(|()| Fault)
    }
    fn save(&mut self) -> Result<(), Fault> {
        match crate::linux::keep::save_now() {
            nonos_serve_wire::save::NOT_SAVED => Err(Fault),
            _ => Ok(()),
        }
    }
}

/// The op a frame that did not read names, when it is one.
fn said_op(frame: &[u8]) -> u8 {
    frame.get(4).copied().filter(|op| (FILE_PUT..=KEEP).contains(op)).unwrap_or(FILE_PUT)
}
