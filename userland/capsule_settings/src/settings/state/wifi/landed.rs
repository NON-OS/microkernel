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

//! What a join's answer comes to on the page. A join is handed to the
//! worker and runs on while the window takes keys, so the radio may have
//! gone off since (its switch, or Airplane mode) and the join still have
//! associated: that one is left at once, and reads neither joined nor
//! failed. Pure, so the host proofs hold it (settings_screen_proofs
//! airplane_mid_join).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landed {
    Joined,
    /// Joined after the radio went off: the network is left.
    LeftOff,
    Failed,
}

/// The answer's `code` with the radio `on` now.
pub fn landed(code: i32, on: bool) -> Landed {
    match (code, on) {
        (0, true) => Landed::Joined,
        (0, false) => Landed::LeftOff,
        _ => Landed::Failed,
    }
}
