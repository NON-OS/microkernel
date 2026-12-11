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
//! The policy store keeps only a network choice this build knows (max_of
//! bounds NetworkRoute by its label table): Settings,
//! the setup commit and a restore all write through set_u8, which refuses
//! every other byte and leaves the stored choice as it was.

use nonos_policy_proto::{route, Field};

use crate::store::{get_u8, set_u8};

#[test]
fn only_the_three_known_routes_are_stored() {
    assert!(set_u8::set(Field::NetworkRoute, route::TOR));
    for b in 0..=u8::MAX {
        let took = set_u8::set(Field::NetworkRoute, b);
        assert_eq!(took, route::known(b), "byte {b}");
        let held = get_u8::get(Field::NetworkRoute);
        if took {
            assert_eq!(held, Some(b), "byte {b}");
        } else {
            assert!(held.is_some_and(route::known), "byte {b} left {held:?}");
        }
    }
    assert!(set_u8::set(Field::NetworkRoute, route::NYM));
}
