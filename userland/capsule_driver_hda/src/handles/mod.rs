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

//! The broker handles a bring-up holds, and the drop that gives them back
//! in the safe order.

mod broker_handles;
mod broker_handles_bus_master_off;
mod broker_handles_claim;
mod broker_handles_drop;
mod broker_handles_irq_grant_id;
mod broker_handles_mmio_user_va;

pub use broker_handles::BrokerHandles;
