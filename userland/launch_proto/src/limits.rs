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

//! The bounds every message here keeps.

/// The longest label: an installed app's name is at most 64 bytes, and the
/// shell's own labels are shorter.
pub const LABEL_MAX: usize = 64;

/// The most entries a list carries: the shell's apps and tools and up to the
/// 256 installed apps the installer lists, with room to spare.
pub const ENTRIES_MAX: usize = 512;

/// The longest list reply: generation, count, and every entry at its longest.
pub const LIST_REPLY_MAX: usize = 4 + 2 + ENTRIES_MAX * (3 + LABEL_MAX);

/// The longest words a launch reply carries, its length being one byte.
pub const WORDS_MAX: usize = 255;

/// The longest launch reply: status, length and words.
pub const LAUNCH_REPLY_MAX: usize = 2 + WORDS_MAX;
