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

//! The stick looked for twice a second, and what Files is shown of it.
//!
//! A stick is looked at once per medium: when it first appears, and again
//! only when the kernel's generation or size says it may be another. One
//! ejected stays "safe to remove" until it is pulled, and is not opened
//! again while it stays in.

use alloc::string::String;

use nonos_foreign_fs::look::{look, Format, Look};

use crate::access::{access, Access};
use crate::eject::{eject, EjectState};
use crate::stick::{Source, Stat, Stick, StickError};

/// How often the stick is looked for. A stick plugged in is shown at the
/// first look after the kernel serves it, so within this and the reads
/// `look` takes.
pub const POLL_MS: u64 = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// No stick in.
    Empty,
    /// The kernel grants this service no reads of a stick.
    NotOpenable,
    Drive(Drive),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drive {
    pub stat: Stat,
    /// The label its tool wrote, or None.
    pub label: Option<String>,
    pub format: Option<Format>,
    pub access: Access,
    pub eject: EjectState,
    /// Anything was written to it since it was looked at.
    pub wrote: bool,
}

pub struct Watch {
    shown: Shown,
    next_ms: u64,
    may_write: bool,
}

impl Watch {
    /// `may_write`: the kernel grants this service writes to a stick.
    pub const fn new(may_write: bool) -> Self {
        Watch { shown: Shown::Empty, next_ms: 0, may_write }
    }

    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    /// Look for the stick when due. True when what is shown changed.
    pub fn tick<S: Stick>(&mut self, now_ms: u64, stick: &mut S) -> bool {
        if now_ms < self.next_ms {
            return false;
        }
        self.next_ms = now_ms.saturating_add(POLL_MS);
        let stat = match stick.stat() {
            Ok(Some(stat)) => stat,
            Ok(None) => return self.show(Shown::Empty),
            Err(StickError::NoRight) => return self.show(Shown::NotOpenable),
            // A stat that failed says nothing new; the next one is asked.
            Err(_) => return false,
        };
        if let Shown::Drive(d) = &self.shown {
            if d.stat == stat {
                return false;
            }
        }
        let seen = look(&mut Source { stick, sectors: stat.sectors, generation: None });
        let (label, format) = match &seen {
            Look::Volume(v) => (v.label.clone(), Some(v.format)),
            _ => (None, None),
        };
        let access = access(&seen, self.may_write);
        let drive = Drive { stat, label, format, access, eject: EjectState::Mounted, wrote: false };
        self.show(Shown::Drive(drive))
    }

    /// The generation to write under, or None when nothing may be written
    /// now: no stick, one not writable, or one ejected or being ejected.
    pub fn writable(&self) -> Option<u32> {
        match &self.shown {
            Shown::Drive(d) if d.access == Access::ReadWrite && d.eject == EjectState::Mounted => {
                Some(d.stat.generation)
            }
            _ => None,
        }
    }

    /// Note that a write was made, so Eject flushes.
    pub fn wrote(&mut self) {
        if let Shown::Drive(d) = &mut self.shown {
            d.wrote = true;
        }
    }

    /// Eject the stick shown. True when what is shown changed.
    pub fn eject<S: Stick>(&mut self, stick: &mut S) -> bool {
        let Shown::Drive(d) = &mut self.shown else { return false };
        if d.eject == EjectState::Safe {
            return false;
        }
        d.eject = eject(d.access, d.wrote, stick);
        true
    }

    fn show(&mut self, shown: Shown) -> bool {
        let changed = self.shown != shown;
        self.shown = shown;
        changed
    }
}
