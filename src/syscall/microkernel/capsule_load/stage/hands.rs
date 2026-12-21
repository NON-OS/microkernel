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

//! What the steps of the books reach outside them (flow.rs): the lock of the
//! books, the frames of a run, the clock and the console. The kernel answers
//! with the lock, the directmap and the frame allocator (kernel.rs), a host
//! proof with a record of each call. The lock of the books is never held
//! while the frame allocator is asked.

use core::fmt;

use super::super::stage_bounds::Pages;
use super::books::Books;
use super::entry::Imprint;
use crate::memory::phys::allocator::FreeReport;
use crate::memory::phys::error::PhysAllocError;

pub(crate) trait Hands {
    /// Frames promised to one run, given back when dropped.
    type Promise;
    /// `f` on the books, in one hold of their lock.
    fn hold<R>(&mut self, f: impl FnOnce(&mut Books<Self::Promise>) -> R) -> R;
    /// Promise the `pages` frames of a run, the reserve left beyond.
    fn promise(&mut self, pages: Pages) -> Option<Self::Promise>;
    /// Zero `pages` frames of the run at `start`, from frame `from`; false,
    /// nothing written, for a unit that cannot be zeroed.
    fn zero(&mut self, start: u64, from: usize, pages: usize) -> bool;
    /// Claim a run of `pages` frames from the promise of the entry.
    fn claim(&mut self, pages: Pages) -> Result<u64, PhysAllocError>;
    /// Free the run of `pages` frames at `start`, zeroed whole by the books,
    /// and say what it came to.
    fn free(&mut self, start: u64, pages: Pages) -> FreeReport;
    /// Serve shootdowns and yield the CPU, between two units of a call.
    fn pause(&mut self);
    /// The second of the clock since boot.
    fn second(&mut self) -> u64;
    /// Frames the allocator has free, and the least it had since boot.
    fn free_frames(&mut self) -> (usize, usize);
    fn line(&mut self, note: &Note);
}

/// A line of the console. None carries a physical address. `Lost` tells a
/// run kept out of the allocator, never freed: a unit that could not be
/// zeroed, or a run claimed for an entry gone before the record.
/// `Reserve` tells a promise refused to keep `FRAME_RESERVE`, an ENOMEM the
/// stage lane tells apart from every other, and the parent of the load.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Note {
    Stale { pid: u32 },
    Orphan { pid: u32 },
    Reserve { pages: usize, parent: u32 },
    LiveAtReuse { pid: u32 },
    Kept { pages: usize, imprint: Imprint },
    Refused { error: PhysAllocError, pages: usize, lost: usize },
    Lost { pages: usize, lost: usize },
    Idle { free: usize, low: usize, lost: usize },
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Note::Stale { pid } => write!(f, "[STAGE] stale entry pid={pid}"),
            Note::Orphan { pid } => write!(f, "[STAGE] orphan pid={pid}"),
            Note::Reserve { pages, parent } => {
                write!(f, "[STAGE] promise refused pages={pages} parent={parent}")
            }
            Note::LiveAtReuse { pid } => write!(f, "[STAGE] live entry at reuse pid={pid}"),
            Note::Kept { pages, imprint } => {
                let child = imprint.child;
                write!(f, "[STAGE-INTEGRITY] run kept by quarantine pages={pages} spawn={child}")?;
                f.write_str(" measurement=")?;
                imprint.measurement.iter().try_for_each(|b| write!(f, "{b:02x}"))
            }
            Note::Refused { error, pages, lost } => {
                write!(f, "[STAGE] free refused {error:?} pages={pages} lost={lost}")
            }
            Note::Lost { pages, lost } => {
                write!(f, "[STAGE] run withheld pages={pages} lost={lost}")
            }
            Note::Idle { free, low, lost } => {
                write!(f, "[STAGE] idle free={free} low={low} entries=0 lost={lost}")
            }
        }
    }
}

/// What a free came to for the books: the line it writes, if any, with
/// `lost` raised by the frames of a refused free.
pub(crate) fn verdict(
    report: FreeReport,
    pages: Pages,
    imprint: Imprint,
    lost: &mut usize,
) -> Option<Note> {
    match report {
        FreeReport::Freed => None,
        FreeReport::Kept => Some(Note::Kept { pages: pages.get(), imprint }),
        FreeReport::Refused(error) => {
            *lost = lost.saturating_add(pages.get());
            Some(Note::Refused { error, pages: pages.get(), lost: *lost })
        }
    }
}
