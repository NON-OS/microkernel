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

/// Whether `bits[1..=16]`, the number of codes of each length, fit a prefix
/// code. Length `l` has room for 2^l codes less the ones the shorter codes
/// already cover, so a count above that room describes no code at all. The
/// table builder walks the counts as given and was never told; one length
/// with 255 codes wrapped its counter and ran off its tables (NKA-2026-043).
pub fn bits_fit(bits: &[u8; 17]) -> bool {
    let mut room: u32 = 1;
    for count in &bits[1..] {
        room <<= 1;
        let count = u32::from(*count);
        if count > room {
            return false;
        }
        room -= count;
    }
    true
}
