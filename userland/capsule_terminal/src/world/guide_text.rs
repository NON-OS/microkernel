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

//! What the walkthrough says at each step: what the thing is, then what to
//! do. Plain words, and the keys named as they are printed on the keys.

use super::guide::{Guide, Step};

impl Guide {
    /// What the current step asks, and its number of three.
    pub fn line(&self) -> Option<(&'static str, &'static str, u8)> {
        match self.step {
            Step::Walk => Some((
                "This is your machine, drawn from its own counters.",
                "Run along the street with the left and right arrows, or A and D.",
                1,
            )),
            Step::Sign => Some((
                "Each lit window is work the kernel is doing right now.",
                "Run to the tall neon sign and press E to read it.",
                2,
            )),
            Step::Console => Some((
                "The console is your shell. Walk to it and press E.",
                "Ctrl+` brings you back out here from anywhere.",
                3,
            )),
            Step::Done => None,
        }
    }

    /// True once, when the walkthrough has been finished or skipped.
    pub fn take_finished(&mut self) -> bool {
        core::mem::take(&mut self.finished)
    }

    /// Whether anything of the guide is drawn over the world.
    pub fn shown(&self) -> bool {
        self.card || self.line().is_some()
    }
}
