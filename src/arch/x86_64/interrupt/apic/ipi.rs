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

//! Re-exports IPI senders: fixed IPIs to one, self, others or all, NMIs to
//! one or others, and AP start and park sequences.

pub use super::ipi_ap::{park_ap, start_ap};
pub use super::ipi_basic::{ipi_all, ipi_one, ipi_others, ipi_self};
pub use super::ipi_nmi::{nmi_one, nmi_others};
