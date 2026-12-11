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
//! Following the owner motion setting: with animations off in the policy
//! store, every animation this process starts lands at its end at once
//! (nonos_toolkit::animation::enabled). Read on theme_follow once-a-second
//! check, on the same port.

use nonos_policy_client::get_bool;
use nonos_policy_proto::Field;
use nonos_toolkit::animation::{enabled, set_enabled};

/// Take the AnimationsEnabled of the store into this process; true when it changed.
pub(super) fn follow(port: u32) -> bool {
    take(get_bool(port, Field::AnimationsEnabled))
}

/// Take one answer from the store: `None`, a store that did not answer,
/// leaves motion as it is. True when motion changed.
pub fn take(answer: Option<bool>) -> bool {
    let Some(on) = answer else { return false };
    if on == enabled() {
        return false;
    }
    set_enabled(on);
    true
}
