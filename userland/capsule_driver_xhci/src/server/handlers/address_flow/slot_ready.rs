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

//! Whether a slot and port are ones an Address Device may name.

use crate::server::context::Context;

pub fn slot_ready(ctx: &Context, slot_id: u8, port_id: u8) -> bool {
    port_id != 0
        && port_id <= ctx.driver.layout.max_ports
        && ctx.driver.slots.is_allocated(slot_id, ctx.driver.layout.max_slots)
        && !ctx.driver.slots.is_addressed(slot_id, ctx.driver.layout.max_slots)
        && !ctx.driver.slots.has_resources(slot_id)
}
