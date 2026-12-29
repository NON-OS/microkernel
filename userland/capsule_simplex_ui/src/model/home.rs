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

//! Where the profile, contacts and messages live: kept on this computer's
//! data volume, live for this session only, or kept and locked until the
//! person unlocks them. The box will say which in one word; until it does,
//! the window says nothing of it. The header keeps one place for it, and
//! shows only the three words it knows.

/// The header's word for what the box said, or None for anything else.
pub fn word(said: &str) -> Option<&'static str> {
    match said {
        "kept" => Some("kept"),
        "live" => Some("live"),
        "locked" => Some("locked"),
        "saved" => Some("saved"),
        "saving" => Some("saving"),
        "not saved yet" => Some("not saved yet"),
        "saved, nearly out of room" => Some("saved, nearly out of room"),
        _ => None,
    }
}
