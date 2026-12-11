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
//! The reader of the tide for a model riding from the volume: a thread of its
//! own on a guarded worker stack, reading each unit the tide starts while
//! the tide computes the one before (`tide_engine::tide::ahead`), sleeping
//! on the futex of the kernel between them. It ends when the model is closed.

use crate::volume::Volume;
use crate::workers::Futex;
use alloc::boxed::Box;
use nonos_libc::WorkerSeat;
use tide_engine::tide::{ahead, Ahead, Parts, Reader};

/// Models riding at once, each with its reader.
const MOST: usize = 4;

static SEATS: [WorkerSeat; MOST] = [const { WorkerSeat::new() }; MOST];

type Reads = Reader<Volume, Futex>;

fn serve(arg: usize) {
    // SAFETY: `arg` is the Box `reading` leaked for this thread alone, and
    // no other thread holds or frees it.
    let reader = unsafe { Box::from_raw(arg as *mut Reads) };
    reader.serve();
}

/// The side of the tide over `parts`, its reader started on a seat of its own;
/// the parts back when no seat is free or the spawn is refused, for the
/// tide to read in place as before, boxed as a Volume is large.
pub fn reading(parts: Parts<Volume>) -> Result<Ahead<Futex>, Box<Parts<Volume>>> {
    let Some(seat) = SEATS.iter().find(|s| !s.busy()) else { return Err(Box::new(parts)) };
    let (tide, reader) = ahead(parts, Futex);
    let raw = Box::into_raw(Box::new(reader));
    match seat.spawn(serve, raw as usize) {
        Ok(_) => Ok(tide),
        Err(_) => {
            // SAFETY: the spawn failed, so no thread took `raw`; this is
            // its only owner again.
            let reader = unsafe { Box::from_raw(raw) };
            drop(tide);
            Err(Box::new(reader.into_parts()))
        }
    }
}
