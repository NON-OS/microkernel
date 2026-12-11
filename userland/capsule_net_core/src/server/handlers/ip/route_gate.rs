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

//! An ICMP message leaves in the clear, so net.ip sends one only on the
//! Direct route, as net.dns resolves only there. The terminal ping and an
//! nsh session both check the route before they ask; this holds it for
//! every capsule that can reach net.ip.

use crate::route_choice::Choice;

/// `chosen` is the choice of the person as nonos_route_choice maps it.
pub fn clear_send_allowed(chosen: Choice) -> bool {
    chosen == Choice::Direct
}
