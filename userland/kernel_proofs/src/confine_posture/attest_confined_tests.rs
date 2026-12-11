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

//! What an attestation the DMA posture of the quote may promise (attest_doc
//! binding.rs): on a release build, a quote saying a unit enforces
//! (`enforcing` = 1, so some unit is in service and no claim sees "no unit")
//! comes from a boot where no claim ever goes ahead unconfined. Checked over
//! every device and every flag the verdict reads.

use super::decide::{verdict, Verdict};

#[test]
fn with_a_unit_enforcing_a_release_build_lets_no_claim_go_unconfined() {
    for bits in 0..64u8 {
        let b = |i: u8| bits >> i & 1 == 1;
        let (requester, covered, port_only, opt_in, posture) = (b(0), b(1), b(2), b(3), b(4));
        // Units in service: a domain is had, or refused by a unit (never "no unit").
        let domain = if b(5) { Ok(()) } else { Err(false) };
        let v = verdict(requester, covered, domain, port_only, (opt_in, true), posture);
        assert_ne!(v, Verdict::Unconfined, "bits {bits:#08b}");
    }
}

#[test]
fn only_a_device_a_unit_translates_and_gave_a_domain_gets_bus_mastering() {
    for bits in 0..64u8 {
        let b = |i: u8| bits >> i & 1 == 1;
        let (requester, covered, port_only, opt_in, posture) = (b(0), b(1), b(2), b(3), b(4));
        let domain = if b(5) { Ok(()) } else { Err(false) };
        let v = verdict(requester, covered, domain, port_only, (opt_in, true), posture);
        let dma = matches!(v, Verdict::Confine | Verdict::Unconfined);
        assert_eq!(dma, requester && covered && domain.is_ok(), "bits {bits:#08b}");
    }
}
