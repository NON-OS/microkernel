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

//! The server's sink client from capsule source, its calls answered by the
//! drivers of `crate::sim` on the sim's clock in place of IPC: the call, its
//! quiet rule and the service lookup are the only parts played here.

mod call;
// Mounted once, at the crate root and in `server`, and named here by the
// paths the client's files use.
use crate::server::{quiet, wire};
use crate::sink_choose as choose;
#[path = "../../../capsule_audio/src/sink/client.rs"]
mod client;
#[path = "../../../capsule_audio/src/sink/control.rs"]
mod control;
mod lookup;
#[path = "../../../capsule_audio/src/sink/pcm.rs"]
mod pcm;
#[path = "../../../capsule_audio/src/sink/switch.rs"]
mod switch;

pub use client::Sink;
