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

//! ESR_EL1 decoding: exception class, data abort ISS and fault status codes.

mod class;
mod class_decode;
mod class_kind;
mod data_abort;
mod esr;
mod fault_status;

pub use class::ExceptionClass;
pub use data_abort::{decode_data_abort, DataAbortInfo};
pub use esr::{decode_esr, EsrDecoded};
pub use fault_status::FaultStatusCode;
