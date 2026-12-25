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
//! Airplane mode on the menu bar in words: "Airplane mode", or "Airplane"
//! where the bar has no room for both, and nothing when even that does not
//! fit or the mode is off. Pure. Held in desktop_proofs.

pub const LONG: &[u8] = b"Airplane mode";
pub const SHORT: &[u8] = b"Airplane";

/// The longest words that `fits` while the mode is `on`: empty when off,
/// or when not even the short word fits.
pub fn fitted(on: bool, fits: impl Fn(&[u8]) -> bool) -> &'static [u8] {
    if !on {
        return b"";
    }
    [LONG, SHORT].into_iter().find(|w| fits(w)).unwrap_or(b"")
}
