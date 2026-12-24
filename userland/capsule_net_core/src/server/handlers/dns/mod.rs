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

//! net.dns: A-record lookups over the DNS sockets of the lease, gated by the chosen route.

mod answer;
mod answered_by;
mod asks;
pub mod dispatch;
mod lookups;
mod never_asked;
pub mod pending;
pub mod reach;
pub mod reach_now;
pub mod resolve_a;
pub mod route_gate;
mod settle;
mod unanswered;
mod verdict;
mod waiting;

pub use dispatch::dispatch;
