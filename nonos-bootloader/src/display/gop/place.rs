// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Where the framebuffer lies, in words: which mapping reaches it is what a
//! photo of the screen has to tell, and the address itself is not said. Pure.

pub fn fb_place(base: u64) -> &'static str {
    match base {
        0 => "nowhere",
        b if b < 1 << 32 => "below 4 GiB",
        b if b < 64 << 30 => "below 64 GiB",
        _ => "above 64 GiB",
    }
}
