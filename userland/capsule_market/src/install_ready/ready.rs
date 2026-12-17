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

//! The whole verdict of one release: the six gates and schema 3 three. The
//! listing answers with it; the readiness row (row.rs) reads the same gates
//! and market_proofs readiness_tests/row.rs holds the two to one verdict.

use nonos_marketplace_abi::{CapsuleRelease, MarketplaceEntry};

use super::checks::evaluate;
use super::market::{escrow, market_gates};
use super::trust::Trust;
use crate::chain_hosts::Host;

pub fn ready(
    signed_index: bool,
    entry: &MarketplaceEntry,
    rel: &CapsuleRelease,
    publisher_signed: bool,
    built_here: bool,
) -> bool {
    let escrow = escrow(entry);
    let trust = Trust::signed(signed_index, rel);
    evaluate(trust, &entry.listing_id, rel, publisher_signed, escrow, built_here).install_ready
        && market_gates(&Host, entry, rel, publisher_signed).all()
}
