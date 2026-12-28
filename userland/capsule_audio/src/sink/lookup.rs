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

//! Finding the drivers the server plays through.

use nonos_libc::{mk_idle_ms, slice::service::service_lookup_into};

use super::choose::{choose, SINKS};

/// The kernel registers the name of a fixed sink when it spawns the driver,
/// before this capsule, and drops it when that driver exits (no controller,
/// or one that never came up); a driver on its way out answers nothing, and
/// is asked again a try later, when its name is gone. The lookup is retried for about two seconds,
/// asleep between tries; it used to be 2000 tries a yield apart, which on an
/// idle machine is a spin and on a busy one has no fixed length.
const LOOKUP_RETRIES: u32 = 100;
const LOOKUP_PAUSE_MS: u64 = 20;

/// The fixed sink `choose` takes, its port and its place in `SINKS`, once
/// one is registered and answers (choose.rs). `said` asks a port whether
/// this machine plays through it, none when it does not answer.
pub(super) fn fixed(said: impl Fn(u32) -> Option<bool>) -> Option<(u32, usize)> {
    (0..LOOKUP_RETRIES).find_map(|tries| {
        if tries > 0 {
            let _ = mk_idle_ms(LOOKUP_PAUSE_MS);
        }
        let ports = SINKS.map(|name| once(name.as_bytes()));
        let last = tries + 1 == LOOKUP_RETRIES;
        let i = choose(ports.map(|p| p.is_some()), |i| ports[i].and_then(&said), last)?;
        Some((ports[i]?, i))
    })
}

/// The port `name` is served on, if it is registered now.
pub(super) fn once(name: &[u8]) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let r = service_lookup_into(&name, Some(&mut port), Some(&mut pid));
    (r == 0 && port != 0).then_some(port)
}
