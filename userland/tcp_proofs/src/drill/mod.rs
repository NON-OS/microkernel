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
//! A packetdrill-format runner over net.tcp on the host (O-N1): scripts
//! are read as data, never linked or copied, and each run against a fresh
//! capsule through the proofs' played peer.

pub mod calls;
pub mod calls_io;
pub mod compare;
pub mod drive;
#[path = "../../../capsule_net_tcp/src/server/handlers/connect/open.rs"]
pub mod open;
pub mod pkt;
pub mod report;
pub mod run;
pub mod script;
pub mod script_line;
