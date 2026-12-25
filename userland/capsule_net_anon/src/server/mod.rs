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

//! The service net.anon serves.

mod caller_group;
mod cold_idle;
mod dispatch;
mod grant;
mod grant_line;
mod handlers;
mod idle;
pub(crate) mod isolation_tag;
mod parse_req;
mod reap;
mod report;
mod request;
mod respond;
mod runner;
mod settled_idle;
mod socks;

pub use runner::run;
