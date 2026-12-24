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

//! The one judgment of what the bound network reaches (`reach`), noted as
//! each lookup an app asked ends and read by OP_REACH and OP_SIGN_IN.

use spin::Mutex;

use super::reach::{Key, Outcome, Reach, Seen};
use crate::state;

static SEEN: Mutex<Seen> = Mutex::new(Seen::new());

/// The lease lookups are judged against now, if one is held.
fn key() -> Option<Key> {
    let lease = state::lease().filter(|l| l.bound)?;
    Some(Key { generation: state::generation(), ip: lease.ip, gw: lease.gw })
}

/// Take a lookup's end into the judgment.
pub fn note(outcome: Outcome) {
    if let Some(key) = key() {
        SEEN.lock().note(key, outcome);
    }
}

/// What the bound network is known to reach; Unknown with no lease.
pub fn now() -> Reach {
    match key() {
        Some(key) => SEEN.lock().judge(key),
        None => Reach::Unknown,
    }
}

/// Whether the bound network wants a sign-in before it leads anywhere.
pub fn sign_in() -> bool {
    key().is_some_and(|key| SEEN.lock().wants_sign_in(key))
}
