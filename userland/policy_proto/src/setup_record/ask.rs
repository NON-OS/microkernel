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

//! The mark that asks setup to put one question again at the next start:
//! whether this machine also runs software installed here. Settings leaves
//! the mark and setup clears it once the question is answered or closed. The
//! mark asks; it grants nothing, and it never holds the answer, which only
//! the person gives, in setup.

/// The tree only Settings and setup reach (capsule_vfs store/owned).
pub const ASK_DIR: &[u8] = b"/nonos/ask";
/// The mark for the "Installed software" question.
pub const ASK_SOFTWARE_PATH: &[u8] = b"/nonos/ask/installed-software";
/// What the file holds while setup is asked to put the question again.
pub const ASK_MARK: [u8; 1] = [1];
/// What it holds once setup took the question: the store overwrites a record
/// only with one of the same length, so a cleared mark is one byte too.
pub const ASK_CLEARED: [u8; 1] = [0];

/// Whether `raw`, the file as read, asks setup to put the question again:
/// the mark exactly, and nothing longer, shorter or else.
pub fn asks_software(raw: &[u8]) -> bool {
    raw == ASK_MARK
}
