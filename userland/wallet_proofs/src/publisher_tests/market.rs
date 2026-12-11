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
//! Each network offers the bond acts of one market: never a ListingBond
//! call where NoxMachineBond sits in the slot of the bond, nor a work listing where
//! the work contracts are not deployed. Release rows follow the
//! ListingRegistry, and their anchors the ProofAnchor beside it.

use nonos_nox_config::{Contract, MAINNET, SEPOLIA};

use crate::publisher::{market_of, Market};

/// The market where exactly `deployed` are.
fn with(deployed: &[Contract]) -> Market {
    Market::serving(|c| deployed.contains(&c))
}

const WORK: [Contract; 3] = [Contract::PublisherBond, Contract::Settlement, Contract::Jury];

#[test]
fn a_work_deployment_offers_the_work_listing_alone() {
    let m = with(&WORK);
    assert_eq!(m, Market::Work { registry: false, anchor: false });
    assert!(m.offers(5), "the work listing");
    assert!((0..5).all(|o| !m.offers(o)), "no bond, agent, unbonding or withdrawal");
    assert!(!m.releases() && !m.anchors(), "no ListingRegistry release rows");
}

#[test]
fn a_work_deployment_with_the_registry_offers_its_release_rows() {
    let registry = with(&[&WORK[..], &[Contract::ListingRegistry]].concat());
    assert_eq!(registry, Market::Work { registry: true, anchor: false });
    assert!(registry.work() && registry.releases() && !registry.anchors());
    assert!(registry.offers(5) && (0..5).all(|o| !registry.offers(o)));
    let both = with(&[&WORK[..], &[Contract::ListingRegistry, Contract::ProofAnchor]].concat());
    assert!(both.releases() && both.anchors());
    let anchor = with(&[&WORK[..], &[Contract::ProofAnchor]].concat());
    assert!(!anchor.releases() && !anchor.anchors(), "no anchor row without a release row");
}

#[test]
fn a_listing_deployment_offers_every_act_but_the_work_listing() {
    let m = with(&[Contract::PublisherBond]);
    assert_eq!(m, Market::Listing);
    assert!((0..5).all(|o| m.offers(o)));
    assert!(!m.offers(5) && m.releases() && m.anchors() && !m.work());
}

#[test]
fn a_network_with_nothing_deployed_offers_nothing() {
    for chain in [MAINNET, SEPOLIA, 1_234] {
        assert_eq!(market_of(chain), Market::None, "chain {chain}");
    }
    assert!((0..8).all(|o| !Market::None.offers(o)) && !Market::None.releases());
}
