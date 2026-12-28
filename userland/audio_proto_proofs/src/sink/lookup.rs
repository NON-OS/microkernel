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

//! Finding the drivers, as capsule_audio/src/sink/lookup.rs finds them, with
//! the names the sim registers and no retries: the sim's drivers are up
//! before the server is.

use super::choose::{choose, SINKS};
use crate::sim;

pub(super) fn fixed(said: impl Fn(u32) -> Option<bool>) -> Option<(u32, usize)> {
    let ports = SINKS.map(|name| once(name.as_bytes()));
    let i = choose(ports.map(|p| p.is_some()), |i| ports[i].and_then(&said), true)?;
    Some((ports[i]?, i))
}

pub(super) fn once(name: &[u8]) -> Option<u32> {
    sim::lookup(name)
}
