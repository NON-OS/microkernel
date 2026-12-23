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

//! The chosen route, and what its transport last said about itself.

use nonos_route_choice::How;
use nonos_route_proof::{route_verdict, RouteReport, RouteVerdict, ROUTE_NYM, ROUTE_TOR};

use super::transport::reports;

pub(super) fn route() -> (RouteVerdict, Option<RouteReport>) {
    let chosen = chosen();
    let latest = match (chosen, reports()) {
        (Some(ROUTE_NYM), Some((nym, _))) => nym,
        (Some(ROUTE_TOR), Some((_, tor))) => tor,
        _ => None,
    };
    (route_verdict(chosen, latest), latest.map(|(r, _)| r))
}

/// The route the person chose, `None` when the store did not answer.
fn chosen() -> Option<u8> {
    let chosen = nonos_route_choice::read();
    (chosen.how != How::Unread).then(|| chosen.choice.byte())
}
