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

//! Where the shell stands with the keyring this boot: the hand-over, made
//! once, and the generation last put on the disk. Nothing is written until
//! the keyring took a hand-over this shell made, and nothing once a list
//! was held back or the store showed a record that was not handed over: a
//! record the shell could not read, or never saw, is never written over.

use nonos_lock::wire::{E_ACCES, E_EXIST, OK};

use super::keep::Fail;
use super::pace::Pace;
use super::seen::{Guard, Seen};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Boot {
    /// Nothing handed over yet.
    #[default]
    Waiting,
    /// The keyring took what this shell handed over: newer lists are written.
    Handed,
    /// Held back or refused: nothing is handed over or written this boot.
    Withheld,
}

#[derive(Default)]
pub struct Roots {
    boot: Boot,
    written: u64,
    said: Option<(u64, Fail)>,
    unread_said: bool,
    pace: Pace,
    /// The hand-over in flight, and whether the one before it, which got
    /// no answer, carried the same.
    tried: Option<Seen>,
    again: bool,
    guard: Guard,
}

impl Roots {
    pub fn boot(&self) -> Boot {
        self.boot
    }

    /// The generation last put on the disk by this shell, 0 for none.
    pub fn written(&self) -> u64 {
        self.written
    }

    pub fn pace(&mut self) -> &mut Pace {
        &mut self.pace
    }

    /// The check before the first write of this boot.
    pub fn guard(&mut self) -> &mut Guard {
        &mut self.guard
    }

    pub fn withhold(&mut self) {
        self.boot = Boot::Withheld;
    }

    /// A hand-over of `seen` is about to be asked of the keyring.
    pub fn handing(&mut self, seen: Seen) {
        self.again = self.tried.as_ref() == Some(&seen);
        self.tried = Some(seen);
    }

    /// The keyring answered the hand-over with `status`. Taken, or refused
    /// by the kernel: the boot is settled on what was handed. Settled
    /// before: only when this shell handed the same a round ago with no
    /// answer; otherwise what the keyring was given is not known here.
    pub fn answered(&mut self, status: i32) {
        let taken = matches!(status, OK | E_ACCES) || (status == E_EXIST && self.again);
        self.boot = match self.tried.take() {
            Some(seen) if taken => {
                self.guard = Guard::new(seen);
                Boot::Handed
            }
            _ => Boot::Withheld,
        };
    }

    /// Whether the keyring offers bytes this shell has not put on the disk.
    pub fn offered(&self, generation: u64, bytes: &[u8]) -> bool {
        self.boot == Boot::Handed && generation != self.written && !bytes.is_empty()
    }

    pub fn kept(&mut self, generation: u64) {
        self.written = generation;
        self.said = None;
    }

    /// The keyring answer did not read as a state. True the first time.
    pub fn unread(&mut self) -> bool {
        !core::mem::replace(&mut self.unread_said, true)
    }

    /// A write of `generation` failed. True the first time it fails this
    /// way: said once, and tried again each round without a word. A record
    /// that was not handed over ends the writes of this boot.
    pub fn failed(&mut self, generation: u64, fail: Fail) -> bool {
        if fail == Fail::Stranger {
            self.boot = Boot::Withheld;
        }
        let first = self.said != Some((generation, fail));
        self.said = Some((generation, fail));
        first
    }
}
