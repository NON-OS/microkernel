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

//! The network of an app over those of the system: the route its grant names
//! (nonos_policy_proto::apps::routes), Nym or Tor, or the system default
//! when it names none or the app has no switch of its own.

use nonos_policy_proto::apps::routes::{route_for_service, NYM, TOR};

use super::choice::{choice, Choice, Chosen, How};

/// The choice for `service`: the route of its app in `app_routes` (None, a store
/// that did not answer) over the system default the store `stored` byte
/// names.
pub fn choice_for(stored: Option<u8>, app_routes: Option<u64>, service: &[u8]) -> Chosen {
    match app_routes.map(|r| route_for_service(r, service)) {
        Some(NYM) => Chosen { choice: Choice::Nym, how: How::Stored },
        Some(TOR) => Chosen { choice: Choice::Tor, how: How::Stored },
        _ => choice(stored),
    }
}
