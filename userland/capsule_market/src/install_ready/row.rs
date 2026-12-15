// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The row `OP_INSTALL_READY` answers: the verdict, the eleven gates in the
//! order of market_proto `GATES`, then the code of the bond. The verdict
//! is read from the gates as written, so no row says ready past a gate it
//! shows failing, and a release a jury withdrew is never ready.

use nonos_market_proto::{BondCode, READINESS_LEN};
use nonos_marketplace_abi::InstallReadiness;

use super::market::MarketGates;

pub fn row(
    base: &InstallReadiness,
    more: &MarketGates,
    code: BondCode,
    taken_down: bool,
) -> [u8; READINESS_LEN] {
    let gates = [
        base.index_signature_valid,
        base.package_url_present,
        base.publisher_signature_present,
        base.validation_passed,
        base.arch_match,
        base.attestation_present,
        more.commerce,
        more.attest,
        more.policy,
        more.price,
        code.passes(),
    ];
    let ready = base.install_ready && !taken_down && gates.iter().all(|&g| g);
    let [g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10] = gates.map(u8::from);
    [u8::from(ready), g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, code as u8]
}
