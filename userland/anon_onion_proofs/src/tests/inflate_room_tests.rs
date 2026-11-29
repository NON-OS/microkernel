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

//! The inflate bound leaves room for the live consensus to grow.

use crate::directory::fetch::response::INFLATED_MAX;

#[test]
fn the_bound_leaves_room_for_the_network_to_grow() {
    /* The microdesc consensus of 27 November 2026: 9,603 relays, 3,438,737
     * bytes inflated. The bound holds more than twice that. */
    const LIVE_INFLATED: usize = 3_438_737;
    const { assert!(INFLATED_MAX >= 2 * LIVE_INFLATED) };
}
