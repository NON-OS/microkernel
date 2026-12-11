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

//! Host and domain name policy: stored names, RFC 1123 validation, getters,
//! setters reached through the policy push, and wiping.

mod get;
mod get_domain;
mod init;
mod names_clear;
mod set;
mod set_domain;
mod state;
mod validate;
mod wipe;

pub use get::get;
pub use get_domain::get_domain;
pub use init::init;
pub(super) use set::set;
pub(super) use set_domain::set_domain;
pub use wipe::wipe;
