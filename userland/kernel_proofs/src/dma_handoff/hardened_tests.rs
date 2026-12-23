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

//! Under the Hardened profile an UNSTOPPED entry refuses the record, but
//! not one naming a chipset bridge, which the kernel always leaves: an
//! Intel LPC bridge at 00:1f.0 or an AMD one at 00:14.3 often has Bus Master
//! fixed on.

use super::dma::*;
use super::dma_rule::{check, DmaRefusal, DmaVerdict};
use super::tests::{good, FB};

fn with_unstopped(bus: u8, devfn: u8) -> DmaHandoff {
    let mut r = good();
    r.count = 2;
    r.masters[1] =
        DmaMaster { segment: 0, bus, devfn, reason: DMA_REASON_UNSTOPPED, ..r.masters[0] };
    r
}

#[test]
fn a_listed_chipset_bridge_is_not_counted_under_hardened() {
    let lpc = |k: (u16, u8, u8)| matches!(k, (0, 0, 0xF8) | (0, 0, 0xA3));
    for devfn in [0xF8, 0xA3] {
        let DmaVerdict::Accepted(a) = check(true, &with_unstopped(0, devfn), Some(FB), true, lpc)
        else {
            panic!("refused for a chipset bridge at {devfn:#x}")
        };
        assert_eq!(a.unstopped, 0);
    }
}

#[test]
fn any_other_listed_function_still_refuses_hardened() {
    let lpc = |k: (u16, u8, u8)| k == (0, 0, 0xF8);
    let r = with_unstopped(0, 0xFA);
    assert_eq!(check(true, &r, Some(FB), true, lpc), DmaVerdict::Refused(DmaRefusal::Unstopped));
    let DmaVerdict::Accepted(a) = check(true, &r, Some(FB), false, lpc) else { panic!() };
    assert_eq!(a.unstopped, 1, "counted on a standard boot");
}
