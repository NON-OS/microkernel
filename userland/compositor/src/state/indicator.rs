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

//! Who has the camera, the microphone or raw network access on, by pid: one
//! turning off leaves it lit while another captures; the upkeep drops the dead.

pub const KIND_CAMERA: u32 = 1;
pub const KIND_MICROPHONE: u32 = 2;
/// net.raw, a lab build's, while a raw socket is open on the lab card.
pub const KIND_RAW_NET: u32 = 3;
/// Every kind shown.
const KINDS: [u32; 3] = [KIND_CAMERA, KIND_MICROPHONE, KIND_RAW_NET];
/// Capturers of one kind at once; one more is refused, never dropped.
pub const MAX_HOLDERS: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Indicators {
    /// Holders by kind, `KIND_CAMERA` first; 0 is a free slot.
    held: [[u32; MAX_HOLDERS]; KINDS.len()],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Kind,
    Full,
}

impl Indicators {
    fn holders(&mut self, kind: u32) -> Result<&mut [u32; MAX_HOLDERS], Refused> {
        let at = KINDS.iter().position(|k| *k == kind).ok_or(Refused::Kind)?;
        Ok(&mut self.held[at])
    }

    /// `pid` turns `kind` on or off; whether what is shown changed.
    pub fn apply(&mut self, kind: u32, on: bool, pid: u32) -> Result<bool, Refused> {
        let before = *self;
        let h = self.holders(kind)?;
        let held = h.iter().position(|&p| p == pid);
        match (on, held) {
            (true, None) => *h.iter_mut().find(|p| **p == 0).ok_or(Refused::Full)? = pid,
            (false, Some(i)) => h[i] = 0,
            _ => {}
        }
        Ok(before.shown(kind) != self.shown(kind))
    }

    pub fn shown(&self, kind: u32) -> bool {
        let mut copy = *self;
        copy.holders(kind).is_ok_and(|h| h.iter().any(|&p| p != 0))
    }

    /// Drop holders that no longer live; whether what is shown changed.
    pub fn reap(&mut self, alive: impl Fn(u32) -> bool) -> bool {
        let before = *self;
        for kind in KINDS {
            if let Ok(h) = self.holders(kind) {
                h.iter_mut().filter(|p| **p != 0 && !alive(**p)).for_each(|p| *p = 0);
            }
        }
        KINDS.iter().any(|k| before.shown(*k) != self.shown(*k))
    }
}
