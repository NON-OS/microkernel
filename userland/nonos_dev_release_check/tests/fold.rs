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
//! The fold of check 5, each way it refuses: a wrong or missing root
//! anchor, a trailer for another root, other caps or a trailer for other
//! caps, and a trailer at another slot.

pub mod support;

use nonos_dev_release_check::Refused;
use support::{anchors, app, hash, refused, OTHER, PROGRAM};

#[test]
fn a_wrong_or_missing_root_anchor_is_refused() {
    let mut a = app(PROGRAM);
    anchors(&mut a)[2] = app(OTHER).root;
    refused(&a, Refused::NoFold, 5);
    anchors(&mut a)[2] = [0; 32];
    refused(&a, Refused::NoRootNamed, 5);
}

#[test]
fn a_trailer_for_another_root_is_refused() {
    let mut a = app(PROGRAM);
    a.trailer = app(OTHER).trailer;
    a.release.zk_trailer_hash = hash(&a.trailer);
    refused(&a, Refused::NoFold, 5);
}

#[test]
fn other_caps_or_a_trailer_for_other_caps_are_refused() {
    let mut a = app(PROGRAM);
    a.release.required_capabilities.pop();
    refused(&a, Refused::NoFold, 5);
    let mut a = app(PROGRAM);
    a.release.required_capabilities.push("use the network".into());
    refused(&a, Refused::NoFold, 5);
    let mut a = app(PROGRAM);
    a.release.required_capabilities.push("run the whole machine".into());
    refused(&a, Refused::Capabilities, 5);
    let mut a = app(PROGRAM);
    let network = nonos_dev::bits_of("use the network").unwrap();
    a.trailer = nonos_dev_root::app_proof_of(PROGRAM, a.required | network).unwrap().trailer;
    a.release.zk_trailer_hash = hash(&a.trailer);
    refused(&a, Refused::NoFold, 5);
}

#[test]
fn a_trailer_at_another_slot_is_refused() {
    let mut a = app(PROGRAM);
    *a.trailer.last_mut().unwrap() = 1;
    a.release.zk_trailer_hash = hash(&a.trailer);
    refused(&a, Refused::NotAppSlot, 5);
}
