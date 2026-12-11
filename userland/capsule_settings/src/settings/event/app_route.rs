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

//! The network of each optional app, from Settings: Enter or Right moves an
//! app to the next route, Left to the one before, through the system
//! default, Nym and Tor; Enter on the summary row puts every app back on
//! the default.

use nonos_policy_proto::apps::routes::{route_of, with_route, ALL_DEFAULT, LABELS};
use nonos_policy_proto::apps::OPTIONAL;
use nonos_policy_proto::Field;

use crate::settings::ipc::op_set_u64;
use crate::settings::state::status::StatusKind;
use crate::settings::state::{cached_value, store_value, FieldValue, State};

use super::report::report;

/// The route of each app as the store gave it; None when it was not read.
pub fn routes(state: &State) -> Option<u64> {
    match cached_value(state, Field::AppRoutes) {
        FieldValue::U64(r) => Some(r),
        _ => None,
    }
}

/// App `index` (the order of OPTIONAL) moved `delta` routes along, round.
pub(super) fn cycle(state: &mut State, index: u8, delta: i32) {
    let Some(app) = OPTIONAL.get(index as usize) else { return };
    let Some(now) = routes(state) else { return unread(state) };
    let count = LABELS.len() as i32;
    let next = (i32::from(route_of(now, app.bit)) + delta).rem_euclid(count) as u8;
    put(state, with_route(now, app.bit, next), LABELS[next as usize]);
}

/// Every app back on the system default.
pub(super) fn all_default(state: &mut State) {
    if routes(state).is_none() {
        return unread(state);
    }
    put(state, ALL_DEFAULT, b"every app on the default network");
}

fn unread(state: &mut State) {
    state.status.set(StatusKind::Error, b"the apps' networks were not read; nothing changed");
}

fn put(state: &mut State, routes: u64, said: &[u8]) {
    match op_set_u64(state.policy_port, Field::AppRoutes, routes) {
        Ok(()) => {
            store_value(state, Field::AppRoutes, FieldValue::U64(routes));
            state.status.set(StatusKind::Ok, said);
        }
        Err(e) => report(state, e),
    }
}
