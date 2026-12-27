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

//! When the boot framebuffer is given back to the console. A display driver's
//! claim that covers it stops the console for as long as such a claim stands;
//! once the last one ends (released, or its holder exited, whether or not it
//! ever lit a screen), the console draws on the boot framebuffer again rather
//! than leaving the machine dark for the rest of the boot.

/// Whether removing a claim gives the boot framebuffer back: the claim covered
/// it, and `covering_left` claims that cover it remain.
pub(crate) const fn gives_back(gone_covered: bool, covering_left: usize) -> bool {
    gone_covered && covering_left == 0
}
