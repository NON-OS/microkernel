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
//! Intel TCB Info and QE Identity for TDX: opened under the TCB Signing
//! certificate and the pinned root, and the platform, the TDX module and
//! the quoting enclave judged against them.

mod doc;
mod field;
mod level;
mod open;
mod qe;

pub use doc::{read as read_tcb_info, Level, Module, TcbInfo};
pub use level::grade;
pub use open::{admitted, open, signed};
pub use qe::{open_qe, qe_grade, qe_judge, read as read_qe_identity, QeIdentity};
