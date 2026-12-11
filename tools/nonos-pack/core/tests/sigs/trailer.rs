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

//! Builds a signature trailer by hand from (tag, bytes) pairs.

pub fn trailer(sigs: &[(u8, &[u8])]) -> Vec<u8> {
    let mut t = vec![sigs.len() as u8];
    for (tag, sig) in sigs {
        t.push(*tag);
        t.extend_from_slice(&(sig.len() as u16).to_be_bytes());
        t.extend_from_slice(sig);
    }
    t
}
