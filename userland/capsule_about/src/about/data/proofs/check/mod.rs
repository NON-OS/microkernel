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

//! The document of the TPM, checked in this window with the same code an nsh
//! client checks a host with (userland/nsh_attest): one reader and one set of
//! checks for one signed form. What needs a release or an enrolment stays
//! with the client; the page of the document says so.

mod document;
mod register;

pub use document::{check, Taken};
pub use register::pcr9;
