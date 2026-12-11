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

//! Re-exports the core APIC operations (id, TPR, EOI, version, max LVT)
//! and `status` with `ApicStatus`.

pub use super::ops_core::{
    eoi, get_tpr, id, max_lvt, read_id_internal, send_eoi, set_tpr, version,
};
pub use super::ops_status::{status, ApicStatus};
