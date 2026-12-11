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

//! A purchase and its install gates go to the chain the market sells the
//! listing on, never a fixed one: a release sold on the local dev chain is
//! bought and its bond read there.

use nonos_nox_config::SEPOLIA;

use super::fixture::listing;
use crate::store::price::{Price, ESCROW, FREE};
use crate::store::purchase_names::{chain_of, names_of};

fn priced(mode: u8, chain_id: u64, trusted: bool) -> crate::store::listing::Listing {
    let mut l = listing(b"linux.qwen-small", b"Qwen");
    let unit = b"install";
    l.known.price = Some(Price { mode, unit, unit_price: 1, payee: [0; 20], trusted, chain_id });
    l
}

fn sold_on(mode: u8, chain_id: u64) -> crate::store::listing::Listing {
    priced(mode, chain_id, true)
}

/// The local test chain of nonos_nox_config, here without its devnet feature.
const DEVNET: u64 = 31_337;

#[test]
fn a_listing_sold_on_the_dev_chain_is_bought_there() {
    let l = sold_on(ESCROW, DEVNET);
    assert_eq!(chain_of(&l), DEVNET);
    assert_eq!(names_of(&l).chain_id, DEVNET, "the names the wallet takes");
    assert_eq!(names_of(&l).listing, b"linux.qwen-small".to_vec());
}

#[test]
fn a_free_listing_keeps_the_chain_its_commerce_names() {
    assert_eq!(chain_of(&sold_on(FREE, DEVNET)), DEVNET, "its bond is read there");
}

#[test]
fn no_chain_known_reads_sepolia() {
    assert_eq!(chain_of(&listing(b"linux.x", b"X")), SEPOLIA, "no price read yet");
    assert_eq!(chain_of(&sold_on(ESCROW, 0)), SEPOLIA, "a commerce that names no chain");
    assert_eq!(chain_of(&sold_on(ESCROW, SEPOLIA)), SEPOLIA);
}

#[test]
fn a_price_no_one_stands_behind_names_no_chain() {
    assert_eq!(
        chain_of(&priced(ESCROW, DEVNET, false)),
        SEPOLIA,
        "an untrusted market picks nothing"
    );
}
