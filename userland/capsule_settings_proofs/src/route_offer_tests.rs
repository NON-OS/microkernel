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

//! The default network as Settings offers it: Direct only in a build that
//! carries it, and a stored byte shown as the route the system takes it as.

use nonos_policy_proto::route::{DIRECT, NYM, TOR};

use crate::route_offer::{route_max, route_taken};

const BUILT: bool = cfg!(feature = "direct-route");

#[test]
fn a_release_build_offers_no_direct() {
    assert_eq!(route_max(), if BUILT { DIRECT } else { TOR });
}

#[test]
fn a_stored_byte_shows_as_the_route_taken() {
    assert_eq!(route_taken(NYM), NYM);
    assert_eq!(route_taken(TOR), TOR);
    assert_eq!(route_taken(DIRECT), if BUILT { DIRECT } else { NYM });
    for b in 3..=u8::MAX {
        assert_eq!(route_taken(b), NYM, "byte {b}");
    }
}
