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

//! Fetching and staging the Nym node directory over HTTP and TLS.

mod api;
mod budget;
mod budget_roles;
pub(crate) mod clock;
mod described;
mod exit_address;
mod fetch_at;
mod http;
mod https;
pub(crate) mod https_stage;
mod keep;
mod lease;
pub(crate) mod list_words;
mod live;
mod requesters;
mod roles;
mod source;
mod stage_exits;
mod stage_gateways;
mod stages;
mod step;
mod tls_io;
pub(crate) mod tls_words;

pub use exit_address::ExitAddress;
pub use http::fetch;
pub(crate) use lease::lease_held;
pub use requesters::{cached as cached_requesters, refresh as refresh_requesters};
pub use source::{parse, DirectorySource};
pub use step::{sync_step, Step};
