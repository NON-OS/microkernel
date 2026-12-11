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

//! One round every `ROUND_MS`, from the start of the shell on: the
//! hand-over until it is made, then the ask for a newer list. A round with
//! no answer puts the next one further off (`state/roots/pace.rs`).

use crate::state::roots::Boot;
use crate::state::Context;

pub fn tick(ctx: &mut Context, now_ms: i64) {
    if !ctx.roots.pace().due(now_ms) {
        return;
    }
    match ctx.roots.boot() {
        Boot::Waiting => super::hand::hand(ctx),
        Boot::Handed => super::keep::keep(ctx),
        Boot::Withheld => {}
    }
}
