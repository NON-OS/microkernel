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

//! Bytes no firmware wrote, as every table at once: every decoder reads them
//! without a panic and holds to each property `check` asserts.

use alloc::vec;

use crate::check;

#[test]
fn random_tables_never_break_a_decoder() {
    let mut x = 0xBB67_AE85_84CA_A73Bu64;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for _ in 0..20_000 {
        let len = (next() % 600) as usize;
        let mut t = vec![0u8; len];
        t.iter_mut().for_each(|b| *b = next() as u8);
        if len >= 8 && next() % 2 == 0 {
            t[4..8].copy_from_slice(&(len as u32).to_le_bytes());
        }
        check::all(&t);
    }
}
