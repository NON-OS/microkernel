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
//! How an opened model is kept: as the machine class names it, held or
//! streamed within its window, or, for a model the class does not name,
//! held when it fits the room left and streamed otherwise.

use tide_engine::catalogue::Entry;
use tide_engine::tiers::{Class, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// those of Not the class: held if it fits these bytes.
    Room(u64),
    /// The class holds it.
    Held,
    /// The class streams it, two of its largest units within these bytes.
    Streamed(u64),
}

pub fn keep(class: Option<&Class>, first: &Entry, room: u64) -> Keep {
    let member = class.and_then(|c| c.members.iter().find(|m| m.tier == first.tier));
    match member.map(|m| m.mode) {
        Some(Mode::Held) => Keep::Held,
        Some(Mode::Streamed { window_mib }) => Keep::Streamed(window_mib << 20),
        None => Keep::Room(room),
    }
}

impl Keep {
    /// Whether a model of `span` bytes is held in memory.
    pub fn holds(self, span: u64) -> bool {
        match self {
            Keep::Room(room) => span <= room,
            Keep::Held => true,
            Keep::Streamed(_) => false,
        }
    }

    /// Whether a streamed model whose largest unit is `max_unit` bytes fits
    /// the window it is kept in: two units, one read while one is used.
    pub fn window_fits(self, max_unit: u64) -> bool {
        match self {
            Keep::Streamed(window) => max_unit.saturating_mul(2) <= window,
            Keep::Room(_) | Keep::Held => true,
        }
    }
}
