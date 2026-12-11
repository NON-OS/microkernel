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

/*
 * The network each optional app leaves through, chosen in its grant: the
 * system default, the Nym mixnet or Tor, two bits an app, the app switch
 * bit (bits.rs) naming its slot. Direct is never the choice of an app: an
 * app that is to leave in the clear takes the system default, and only a
 * development build has a Direct default (nonos_route_choice).
 */

use super::table::bit_for_service;

/// The app follows the default network of the system.
pub const DEFAULT: u8 = 0;
pub const NYM: u8 = 1;
pub const TOR: u8 = 2;

/// Every app on the system default.
pub const ALL_DEFAULT: u64 = 0;

/// The labels Settings shows, by route.
pub const LABELS: [&[u8]; 3] = [b"System default", b"Nym mixnet", b"Tor"];

/* The slot of the app whose switch is `bit`, or None for no one app. */
fn slot(bit: u8) -> Option<u32> {
    (bit.count_ones() == 1).then(|| 2 * bit.trailing_zeros())
}

/// The route the app whose switch is `bit` takes in `routes`.
pub fn route_of(routes: u64, bit: u8) -> u8 {
    slot(bit).map_or(DEFAULT, |s| ((routes >> s) & 3) as u8)
}

/// `routes` with the app whose switch is `bit` on `route`; unchanged for a
/// bit that is no one app or a route that is none of the three.
pub fn with_route(routes: u64, bit: u8, route: u8) -> u64 {
    match slot(bit) {
        Some(s) if route <= TOR => (routes & !(3 << s)) | (u64::from(route) << s),
        _ => routes,
    }
}

/// Whether every slot names one of the three routes and nothing lies past
/// the eight apps' sixteen bits.
pub fn valid(routes: u64) -> bool {
    routes >> 16 == 0 && (0..8).all(|i| (routes >> (2 * i)) & 3 <= u64::from(TOR))
}

/// The route the service `service` takes, by the slot of its app; the default
/// for a service no switch covers.
pub fn route_for_service(routes: u64, service: &[u8]) -> u8 {
    route_of(routes, bit_for_service(service))
}
