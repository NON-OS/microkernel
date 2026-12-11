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

//! What a task has used against its limit.

use crate::graph::{Allowance, Unit};

/// `used` keeps `wall` in milliseconds, the limit in seconds.
pub fn reached(used: &Allowance, limit: &Allowance, unit: Unit) -> bool {
    match unit {
        Unit::Wall => used.get(unit) >= limit.get(unit).saturating_mul(1000),
        _ => used.get(unit) >= limit.get(unit),
    }
}

/// The first unit the task has gone past, attempts aside: an attempt is
/// counted as it starts, so reaching that limit still lets it finish.
pub fn over(used: &Allowance, limit: &Allowance) -> Option<Unit> {
    [Unit::Nox, Unit::Tokens, Unit::Wall].into_iter().find(|u| match u {
        Unit::Wall => used.get(*u) > limit.get(*u).saturating_mul(1000),
        _ => used.get(*u) > limit.get(*u),
    })
}

pub fn add(used: &mut Allowance, unit: Unit, amount: u64) {
    used.set(unit, used.get(unit).saturating_add(amount));
}
