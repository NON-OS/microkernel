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
//! The sideband refusal against a model that walks every byte a transaction
//! names: refused exactly when one of them, as the 20 address bits of the
//! AUX header carry it, is MSTM_CTRL or a message buffer. A transaction of
//! no bytes names one, as the header sends it.

use super::rng::Rng;
use crate::dp::sideband::refused;

fn model(addr: u32, len: usize) -> bool {
    (0..len.clamp(1, 1 << 20) as u32)
        .map(|i| addr.wrapping_add(i) & 0xF_FFFF)
        .any(|a| a == 0x111 || (0x1000..0x1800).contains(&a))
}

#[test]
fn every_byte_a_transaction_names_is_held_to_the_header_address() {
    let edges = [0x111, 0x1000, 0x17FF, 0x10_0111, 0xFFF0_1000, 0xF_FFF0, u32::MAX];
    for addr in edges {
        for len in [0, 1, 16, 0x200, 0x2000] {
            assert_eq!(refused(addr, len), model(addr, len), "{addr:#x} for {len}");
        }
    }
    let mut r = Rng::new(7);
    for _ in 0..20_000 {
        let addr = r.next() as u32;
        let addr = if r.next() & 1 == 0 { addr & 0x30_1FFF } else { addr };
        let len = (r.next() % 0x3000) as usize;
        assert_eq!(refused(addr, len), model(addr, len), "{addr:#x} for {len}");
    }
    assert!(refused(0, 1 << 21), "a transaction over the whole space");
    assert!(!refused(0xF_FFF0, 16) && !refused(0x1800, 1), "ordinary DPCD at the edges");
}
