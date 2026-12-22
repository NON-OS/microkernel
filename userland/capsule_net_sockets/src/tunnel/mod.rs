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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! Stream sockets connected off Direct, carried through net.anon (Tor) or
//! net.socks5 (Nym) by this service, so a program keeps its socket, its
//! descriptor and its readiness whatever network it leaves through.

mod io;
mod open;
mod pump;
pub mod rules;
mod settle;
mod table;

pub use io::{close, recv, send};
pub use open::begin;
pub use pump::pump;
pub use table::{wait_ms, Owed};
