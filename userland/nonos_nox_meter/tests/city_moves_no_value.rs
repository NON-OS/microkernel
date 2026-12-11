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

//! The City moves no value (R11 of the NOX requests): the Agora panel of
//! the City capsule carries visits and messages, and no meter op that pays,
//! posts a purchase, drains vouchers or takes an order admits it. The names
//! are read from the City manifest, so an endpoint added to it that one of
//! the paying roles names fails here.

use nonos_nox_meter::caller::{op_role, Role};
use nonos_payment_proto::PURCHASE_TAKE_READY;
use nonos_payment_proto::{OP_PURCHASE, PURCHASE_POST, PURCHASE_READY, PURCHASE_TAKE};

const CITY_MK: &str = include_str!("../../capsule_city/Capsule.mk");
const CITY: u32 = 52;

/// Every registry name the City capsule may own: its handle and the last
/// field of each endpoint it declares.
fn city_names() -> Vec<String> {
    let value = |l: &str| l.split_once(":=").map(|(_, v)| v.trim().to_string());
    let mut names = Vec::new();
    for line in CITY_MK.lines() {
        if line.starts_with("CAPSULE_HANDLE") {
            names.extend(value(line));
        }
        if line.starts_with("CAPSULE_") && line.contains("_ENDPOINT") {
            names.extend(value(line).and_then(|v| v.rsplit(':').next().map(str::to_string)));
        }
    }
    names
}

fn city_registry(name: &[u8]) -> Option<u32> {
    city_names().iter().any(|n| n.as_bytes() == name).then_some(CITY)
}

#[test]
fn the_city_manifest_names_what_this_test_reads() {
    let names = city_names();
    assert!(names.contains(&"app.city".to_string()), "{names:?}");
    assert!(names.len() >= 3, "handle, service and reply: {names:?}");
}

#[test]
fn no_meter_op_but_the_open_ones_admits_the_city() {
    for op in 0..=u16::MAX {
        let Some(role) = op_role(op, &[0]) else { continue };
        assert_eq!(role.admits(CITY, city_registry), role == Role::Anyone, "op {op} {role:?}");
    }
    for sub in [PURCHASE_POST, PURCHASE_TAKE, PURCHASE_READY, PURCHASE_TAKE_READY] {
        let role = op_role(OP_PURCHASE, &[sub]).expect("a purchase sub-op");
        assert!(!role.admits(CITY, city_registry), "purchase {sub} {role:?}");
    }
}

#[test]
fn no_paying_role_names_a_city_endpoint() {
    let paying = [Role::Wallet, Role::Settle, Role::Payer, Role::Buyer, Role::Deliverer];
    let roles = [&paying[..], &[Role::Install, Role::Store, Role::Gate]].concat();
    for role in roles {
        for name in role.names() {
            assert!(city_registry(name).is_none(), "{role:?} names {name:?} of the City");
        }
    }
}
