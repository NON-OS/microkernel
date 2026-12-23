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
//! Which of net.tcp's errors mean net.core had no network for a dial.

use crate::tcp_client::errno::{network_down, E_ERRNO, E_REFUSED, E_TIMEOUT, NOT_UP, NO_ROUTE};

#[test]
fn no_link_and_no_route_are_no_network_and_a_refusal_is_not() {
    assert!(network_down(E_ERRNO + NOT_UP));
    assert!(network_down(E_ERRNO + NO_ROUTE));
    for errno in [E_REFUSED, E_TIMEOUT, NOT_UP, NO_ROUTE, E_ERRNO] {
        assert!(!network_down(errno), "{errno}");
    }
}
