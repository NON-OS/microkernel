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

//! HTTP to a mirror, over the network the person chose.

mod ask;
pub(super) mod conn;
mod conn_io;
pub(super) mod tor;
/* Waiting for Tor before an install downloads, the fetcher's own rule. */
#[cfg(feature = "dev-mirror")]
pub(super) mod direct;
pub(super) mod get;
pub(super) mod gone;
mod keep;
mod part;
pub(super) mod reach;
mod reopen;
pub(super) mod resume;
pub(super) mod resume_loop;
pub(super) mod route;
pub(super) mod stream;
#[path = "../../../../../capsule_model_fetch/src/get/tor_wait.rs"]
mod tor_wait;
pub(super) use get::*;
pub(super) use reach::*;
