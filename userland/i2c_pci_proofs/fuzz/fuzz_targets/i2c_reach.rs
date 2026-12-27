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

//! Any declared addresses and any run of writes, reads and refusals a
//! client makes, through the bus driver's own reach and request reader
//! mounted by i2c_pci_proofs: the reach never holds address 0 or one wider
//! than seven bits, a read only ever keeps or narrows what it allows and
//! narrows to one address alone, a refusal falls back inside what was
//! declared and never to a refused address, and a request's body is the
//! length its header names.

#![no_main]

use i2c_pci_proofs::protocol::{parse, HDR_LEN};
use i2c_pci_proofs::transaction::Reach;
use libfuzzer_sys::fuzz_target;

fn allowed(r: &Reach) -> Vec<u8> {
    (0..=255u8).filter(|&a| r.allows(a)).collect()
}

fuzz_target!(|data: &[u8]| {
    let Some((&n, rest)) = data.split_first() else { return };
    let (decl, steps) = rest.split_at((usize::from(n % 8) * 3).min(rest.len()));
    let mut reach =
        Reach::declared(decl.chunks_exact(3).map(|c| (c[0], u16::from_le_bytes([c[1], c[2]]))));
    let (fallback, mut refused) = (reach, Reach::default());
    let mut was = allowed(&reach);
    assert!(was.iter().all(|&a| (1..=0x7F).contains(&a)), "never 0, never wider than 7 bits");
    for s in steps.chunks(8).take(64) {
        // A step of one byte refuses that address, as OP_REFUSE_HID does.
        if let ([addr], Some(reg)) = (s, reach.desc_reg(s[0])) {
            refused = refused.with(*addr, reg);
            reach = fallback.without(&refused);
            let now = allowed(&reach);
            assert!(!now.contains(addr), "a refused address stays out");
            assert!(
                now.iter().all(|&a| fallback.allows(a) && !refused.allows(a)),
                "inside what was declared"
            );
            was = now;
            continue;
        }
        let (addr, w, r) = (s[0], s.get(1..3).unwrap_or(&[]), s.get(3..).unwrap_or(&[]));
        let before = reach;
        reach = reach.answered(addr, w, r).map_or(reach, |d| Reach::declared([d]));
        let now = allowed(&reach);
        assert!(now.iter().all(|a| was.contains(a)), "the reach never widens");
        if now != was {
            assert_eq!(now, vec![addr], "it narrows to the one address that answered");
            assert!(before.allows(addr));
        }
        was = now;
    }
    if let Some((_, body)) = parse(rest) {
        let len = u32::from_le_bytes(rest[16..20].try_into().unwrap()) as usize;
        assert_eq!(body, &rest[HDR_LEN..HDR_LEN + len], "the body the header names");
    }
});
