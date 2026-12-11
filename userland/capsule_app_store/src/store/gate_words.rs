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

//! Each install gate as a sentence, both when it passes and when it fails,
//! short enough for one gate row of the detail pane. The bond row says what
//! the market read of the bond, or that it has not read one yet. A release
//! vouched for on this machine passes the catalogue and validation gates on
//! the trust of the person, and its rows say so rather than name the operator.

use nonos_market_proto::BondCode;

use super::verdict::BOND_GATE;

/// What each gate before the bond says when it passes, in `GATES` order.
pub const PASSED: [&[u8]; 10] = [
    b"The marketplace operator signed the catalogue",
    b"It names a package and its hashes",
    b"The publisher signed this release",
    b"The operator validated this release",
    b"It runs on this kind of machine",
    b"It carries a proof the system accepts",
    b"It is free, or publisher and payee signed it",
    b"It is free, or the payee attested to it",
    b"It needs no guest policy, or has a valid one",
    b"Its shown price matches what it sells",
];

/// What each gate before the bond says when it fails, in `GATES` order.
pub const FAILED: [&[u8]; 10] = [
    b"The catalogue signature did not verify",
    b"It names no package to fetch",
    b"The publisher signature did not verify",
    b"The operator has not validated this release",
    b"It is built for another kind of machine",
    b"It carries no proof the system accepts",
    b"Publisher and payee have not both signed it",
    b"The payee has not attested to this release",
    b"Its guest policy is missing or not valid",
    b"Its shown price contradicts what it sells",
];

/// What a passing gate says in place of its `PASSED` sentence when the
/// release names this machine as its validator, by gate.
pub const VOUCHED: [(usize, &[u8]); 3] = [
    (0, b"Published and signed on this machine"),
    (3, b"You trusted this developer key on this machine"),
    (5, b"Proved by this machine at build, not portable"),
];

/// The sentence on a gate row. The bond row reads its code, so a bond not
/// read yet says so rather than reading as a failure. `vouched` is whether
/// the release shown names this machine as its validator.
pub fn said(gate: usize, pass: bool, bond: BondCode, vouched: bool) -> &'static [u8] {
    let local = VOUCHED.iter().find(|(g, _)| pass && vouched && *g == gate);
    if let Some((_, words)) = local {
        return words;
    }
    let words = if pass { PASSED } else { FAILED };
    match gate {
        BOND_GATE => bond_said(bond),
        i => words.get(i).copied().unwrap_or_default(),
    }
}

/// The bond row, by the code the market wrote.
pub fn bond_said(bond: BondCode) -> &'static [u8] {
    match bond {
        BondCode::NotNeeded => b"It sells nothing that needs a seller bond",
        BondCode::Active => b"The seller holds an active bond",
        BondCode::Unread => b"The bond of the seller has not been read yet",
        BondCode::NotThisListing => b"The bond is for another payee or publisher key",
        BondCode::Inactive => b"The bond of the seller is not active",
        BondCode::BelowMinimum => b"The bond of the seller is too small",
        BondCode::PriceAboveBond => b"Its escrow price is more than the bond covers",
        BondCode::NotBought => b"Not bought yet: buy it in the wallet first",
        BondCode::WorkDiffers => b"Its listing on chain differs from the one shown",
    }
}
