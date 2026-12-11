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

//! The names a purchase goes by: the listing, its default release, and the
//! chain the market sells it on, where it is bought and its bond read.

use alloc::vec::Vec;

use nonos_nox_config::SEPOLIA;
use nonos_payment_proto::Names;

use super::listing::Listing;

/// The chain a listing is sold on, as its commerce names it, once its
/// publisher and payee both stand behind it. Before that, or when it names
/// none, Sepolia, where the contracts run.
pub fn chain_of(l: &Listing) -> u64 {
    let trusted = l.known.price.filter(|p| p.trusted);
    trusted.map(|p| p.chain_id).filter(|c| *c != 0).unwrap_or(SEPOLIA)
}

/// The names the purchase of a listing goes by: its default release,
/// on the chain the listing is sold on.
pub fn names_of(l: &Listing) -> Names {
    Names { chain_id: chain_of(l), listing: l.id.clone(), release: Vec::new() }
}
