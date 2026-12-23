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

//! A UDP datagram leaves in the clear, so net.core sends one only on the
//! Direct route, as its ICMP and DNS handlers send and resolve only there.
//! A port takes datagrams in from anyone, so one is bound, read and kept
//! only there too: off Direct a RECV is refused and the reap unbinds every
//! port (`server/reap.rs`).

use crate::route_choice::Choice;

/// `chosen` is the choice of the person as nonos_route_choice maps it.
pub fn clear_send_allowed(chosen: Choice) -> bool {
    chosen.is_direct()
}
