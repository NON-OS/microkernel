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

//! Configure Endpoint issued for a slot and waited on.

use super::run_command::run_command;
use crate::error::{XhciError, XhciResult};
use crate::rings::command::CommandRing;
use crate::rings::event::EventRing;
use crate::trb::commands::configure_endpoint_command;
pub fn issue_configure_endpoint(
    doorbell_base: u64,
    intr_base: u64,
    cmd_ring: &mut CommandRing,
    evt_ring: &mut EventRing,
    input_context_phys: u64,
    slot_id: u8,
) -> XhciResult<()> {
    let trb = configure_endpoint_command(input_context_phys, slot_id, cmd_ring.cycle() != 0);
    let completion = run_command(doorbell_base, intr_base, cmd_ring, evt_ring, trb)?;
    if completion.slot_id != slot_id {
        return Err(XhciError::UnexpectedCompletionSlot);
    }
    Ok(())
}
