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

//! `release`: a thought gives back every page it holds.

use super::types::{Kv, Pool};

/// Give back `kv` share of each of its pages; a page no thought holds any
/// more returns to the free list. A joined or ended thought is released.
pub fn release(pool: &mut Pool, kv: Kv) {
    let mut i = 0;
    while i < kv.pages.len() {
        let p = kv.pages[i] as usize;
        if p < pool.refs.len() && pool.refs[p] > 0 {
            pool.refs[p] -= 1;
            if pool.refs[p] == 0 {
                pool.free.push(p as u32);
            }
        }
        i += 1;
    }
}
