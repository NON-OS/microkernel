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

//! The turns a client takes outside draw and present: the buffer the layer
//! was first submitted with, a drawn buffer whose present the compositor
//! refused, and one whose present had no answer in time.

use super::super::swapchain_damage::Stale;
use super::{Chain, Misuse, Slot};

impl Chain {
    /// Buffer `i`, never drawn by this chain, is what the layer was first
    /// submitted with: shown from now on. Only while nothing is shown.
    pub fn adopt(&mut self, i: usize) -> Result<(), Misuse> {
        if self.slots[..self.count].iter().any(|s| *s != Slot::Free) {
            return Err(Misuse::AlreadyStarted);
        }
        self.slot(i).ok_or(Misuse::NoSuchBuffer)?;
        self.slots[i] = Slot::Shown;
        self.stale[i] = Stale::None;
        Ok(())
    }

    /// Buffer `i` was drawn but its present was refused: free again, and
    /// out of date as a whole, since what it holds was never shown.
    pub fn cancel(&mut self, i: usize) -> Result<(), Misuse> {
        match self.slot(i) {
            None => Err(Misuse::NoSuchBuffer),
            Some(Slot::Drawing) => {
                (self.slots[i], self.stale[i]) = (Slot::Free, Stale::Whole);
                Ok(())
            }
            Some(_) => Err(Misuse::NotDrawing),
        }
    }

    /// The buffer the compositor shows, if any.
    pub fn shown(&self) -> Option<usize> {
        self.slots[..self.count].iter().position(|s| *s == Slot::Shown)
    }

    /// Buffer `i` was drawn and presented, and no answer came in time: the
    /// compositor may have taken it, or may take it yet. It is `Held`
    /// against its release count read before the present, never handed out
    /// until that count moves. The buffer shown until now stays shown, its
    /// count then kept: moved past, the compositor took the present and let
    /// that one go (`fence`). Every other buffer is out of date as a whole.
    pub fn ran_out(&mut self, i: usize, fence_of: impl Fn(usize) -> u32) -> Result<(), Misuse> {
        match self.slot(i) {
            None => return Err(Misuse::NoSuchBuffer),
            Some(Slot::Drawing) => {}
            Some(_) => return Err(Misuse::NotDrawing),
        }
        self.slots[i] = Slot::Held { fence_was: fence_of(i) };
        for j in 0..self.count {
            if self.slots[j] == Slot::Shown && self.unsure[j].is_none() {
                self.unsure[j] = Some(fence_of(j));
            }
            self.stale[j] = Stale::Whole;
        }
        Ok(())
    }

    /// Whether a buffer presented with no answer is still held as the
    /// compositor's: while it is, a window of two buffers has none to draw in.
    pub fn held(&self) -> bool {
        self.slots[..self.count].iter().any(|s| matches!(s, Slot::Held { .. }))
    }

    /// The shown buffer `j` was released while a present had no answer:
    /// the compositor took that present. What it holds is shown; `j` is free.
    pub(super) fn took_late(&mut self, j: usize) {
        if let Some(h) =
            self.slots[..self.count].iter().position(|s| matches!(s, Slot::Held { .. }))
        {
            self.slots[h] = Slot::Shown;
            self.stale[h] = Stale::None;
        }
        self.slots[j] = Slot::Free;
        self.unsure[j] = None;
    }
}
