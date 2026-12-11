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

//! The choice read from the policy store, asked afresh on each call, so a
//! change in Settings holds from the next connection. The only code in the
//! system that reads the stored byte (nonos-ci/check-route-choice.sh).

use nonos_policy_proto::Field;

use crate::app::choice_for;
use crate::choice::{choice, Chosen};

/// The choice of the person now.
pub fn read() -> Chosen {
    let port = nonos_policy_client::lookup();
    choice(port.and_then(|p| nonos_policy_client::get_u8(p, Field::NetworkRoute)))
}

/// The choice for the app `service`: its own route when its grant names one,
/// else the default of the person, both asked afresh.
pub fn read_for(service: &[u8]) -> Chosen {
    let port = nonos_policy_client::lookup();
    let stored = port.and_then(|p| nonos_policy_client::get_u8(p, Field::NetworkRoute));
    let routes = port.and_then(|p| nonos_policy_client::get_u64(p, Field::AppRoutes));
    choice_for(stored, routes, service)
}
