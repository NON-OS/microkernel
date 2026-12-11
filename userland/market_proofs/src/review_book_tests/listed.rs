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

//! A review is kept only for a release the market lists: the listing and
//! the package hash of one of its releases, both.

use crate::market_store::Store;
use crate::release_tests::index;

#[test]
fn a_release_is_listed_only_under_its_own_listing() {
    let mut store = Store::empty();
    let mut catalogue = index();
    let mut second = catalogue.entries[0].clone();
    second.listing_id = "community.second".into();
    second.releases.iter_mut().for_each(|r| r.package_hash = [0x55; 32]);
    catalogue.entries.push(second);
    let entry = &catalogue.entries[0];
    let (id, package) = (entry.listing_id.clone(), entry.releases[0].package_hash);
    let other = catalogue.entries.iter().find(|e| e.listing_id != id).map(|e| e.listing_id.clone());
    let releases = catalogue.entries.iter().map(|e| e.releases.len()).sum();
    assert!(!store.lists_release(id.as_bytes(), &package), "nothing loaded yet");
    store.install(catalogue, true, vec![true; releases]);
    assert!(store.lists_release(id.as_bytes(), &package));
    assert!(!store.lists_release(id.as_bytes(), &[0xee; 32]), "a package it does not list");
    let other = other.expect("the fixture lists two apps");
    assert!(!store.lists_release(other.as_bytes(), &package), "the package of another listing");
    assert!(!store.lists_release(b"community.nowhere", &package));
}

#[test]
fn the_release_a_review_written_here_names_is_the_one_an_install_takes() {
    let mut store = Store::empty();
    let mut catalogue = index();
    let entry = &catalogue.entries[0];
    let (id, first) = (entry.listing_id.clone(), entry.releases[0].package_hash);
    assert_eq!(store.default_package(id.as_bytes()), None, "nothing loaded yet");
    let mut escrow = catalogue.entries[0].clone();
    escrow.listing_id = "community.escrow".into();
    escrow.releases.iter_mut().for_each(|r| r.package_hash = [0; 32]);
    catalogue.entries.push(escrow);
    let releases = catalogue.entries.iter().map(|e| e.releases.len()).sum();
    store.install(catalogue, true, vec![true; releases]);
    assert_eq!(store.default_package(id.as_bytes()), Some(first));
    assert_eq!(store.default_package(b"community.escrow"), None, "pinned by its chunk root");
    assert_eq!(store.default_package(b"community.nowhere"), None);
}
