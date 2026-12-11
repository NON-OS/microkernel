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

//! The t8110 DART PARAMS and entries from any bytes: any PARAMS3 and
//! PARAMS4 are read or refused without a panic, and a geometry read always
//! reaches every input bit; any address and access make a page entry
//! exactly when the address is a 16 KiB page an entry can hold and the
//! access reads or writes, and that entry reads back as what it was made
//! from.

#![no_main]

use apple_proofs::dart::geometry::{from_params, LEVEL_BITS, PAGE, PAGE_SHIFT};
use apple_proofs::dart::pte::{self, Access, PA_LIMIT};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(w) = data.get(..17) else { return };
    let p3 = u32::from_le_bytes(w[0..4].try_into().unwrap());
    let p4 = u32::from_le_bytes(w[4..8].try_into().unwrap());
    if let Ok(g) = from_params(p3, p4) {
        assert!(PAGE_SHIFT + LEVEL_BITS * g.levels >= g.ias && g.ias <= g.oas);
        assert!((1..=256).contains(&g.streams) && g.levels >= 2);
    }
    let pa = u64::from_le_bytes(w[8..16].try_into().unwrap());
    let bits = w[16];
    let access = Access { read: bits & 1 != 0, write: bits & 2 != 0, cached: bits & 4 != 0 };
    let holdable = pa % PAGE == 0 && pa < PA_LIMIT;
    match pte::page(pa, access) {
        Some(e) => {
            assert!(holdable && (access.read || access.write));
            assert_eq!((pte::valid(e), pte::target(e), pte::access(e)), (true, pa, access));
        }
        None => assert!(!holdable || !(access.read || access.write)),
    }
    assert_eq!(pte::table(pa).map(pte::target), holdable.then_some(pa));
});
