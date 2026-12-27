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

//! The status a connect that failed is answered with: what the caller
//! hears for each way a stream connect can fail.

use crate::clients::tcp;
use crate::protocol::{E_CONN_REFUSED, E_NO_TRANSPORT, E_ROUTE_REFUSED};

use super::verdict::Verdict;

/// The status a connect that never came up is answered with. A connection
/// the peer reset reads as ECONNREFUSED, a status every runtime names
/// already; a deadline that passed, or a connection net.tcp lost, has no
/// status of its own, so it stays NO_TRANSPORT, ENOTCONN to a connect.
pub fn failed_status(verdict: &Verdict) -> u16 {
    match verdict {
        Verdict::Refused => E_CONN_REFUSED,
        _ => E_NO_TRANSPORT,
    }
}

/// The status a connect net.tcp would not even start is answered with: the
/// route refusing it, said as such, or NO_TRANSPORT for anything else.
pub fn unstarted_status(net_tcp: u16) -> u16 {
    if net_tcp == tcp::E_REFUSED {
        E_ROUTE_REFUSED
    } else {
        E_NO_TRANSPORT
    }
}
