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
//! On a machine whose AMD units are in service, a message is remapped by
//! them or refused; VT-d's remapping is asked only with no AMD unit in
//! service. Refused, even under the development opt-in: the AMD device
//! table refuses a compatibility format message as well.

use super::amd_route::{amd_route, AmdRoute};
use super::remap_rule::{outcome, Attempt, Outcome};

#[test]
fn amd_units_remap_or_refuse() {
    assert_eq!(amd_route(true, true), AmdRoute::Remap);
    assert_eq!(amd_route(true, false), AmdRoute::Refuse);
    assert_eq!(amd_route(false, false), AmdRoute::Elsewhere);
    assert_eq!(amd_route(false, true), AmdRoute::Elsewhere, "no unit in service remaps nothing");
}

#[test]
fn a_refused_message_stays_refused_under_the_opt_in() {
    let src = include_str!("../../../../src/hardware/broker/irq/bind/remap_vendor.rs");
    assert!(src.contains("AmdRoute::Refuse => return (Attempt::Failed, None),"));
    assert!(src.contains("match amd_route(is_enforcing(), intr::is_remapping()) {"));
    assert_eq!(outcome(Attempt::Failed, true), Outcome::Refused);
    assert_eq!(outcome(Attempt::Failed, false), Outcome::Refused);
}
