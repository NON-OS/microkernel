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

use crate::browser::http;

/// Why a response could not be read, with the numbers that say so.
///
/// "bad response" alone told a reader nothing, and it covered different
/// things: a body that stopped short of what its headers promised, bytes
/// that were never an HTTP response at all, and framing or codings that
/// could not be read. A response that reads but whose connection closed
/// early is told as cut short.
pub(super) fn incomplete(raw: &[u8]) -> alloc::string::String {
    let why = match http::response::read(raw) {
        Err(why) => why,
        Ok(_) => http::response::cut_short(raw),
    };
    why.words()
}
