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
//! A datagram socket bound to port 0 asks for any free port, as every UDP
//! client does that never chooses one. The service picks from the dynamic
//! range (RFC 6335: 49152 to 65535), starting each search where the last one
//! left off, so ports are not handed out again at once after a close, and
//! net.core, which knows which ports are held, is the judge of each try.

use core::sync::atomic::{AtomicU16, Ordering};

pub const FIRST: u16 = 49152;
pub const SPAN: u16 = u16::MAX - FIRST + 1;
/// Tries before giving up: net.core answers the same for a port that is
/// taken and a table that is full, so a full table is not searched through.
pub const TRIES: u16 = 32;

static NEXT: AtomicU16 = AtomicU16::new(0);

/// The `i`th port to try after `start` (an offset into the range).
pub fn candidate(start: u16, i: u16) -> u16 {
    FIRST + ((u32::from(start) + u32::from(i)) % u32::from(SPAN)) as u16
}

/// What one try at a port came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Try {
    Taken,
    /// Held, or refused in a way another port may not be.
    PassedOver,
    /// Refused in a way every port is, with this status: trying on would
    /// ask net.core again for nothing and hide why.
    Refused(u16),
}

/// The first port `try_bind` takes, of at most `TRIES` from where the last
/// search stopped; Ok(None) when every one was passed over, Err at the
/// first refusal that holds for any port.
pub fn pick(mut try_bind: impl FnMut(u16) -> Try) -> Result<Option<u16>, u16> {
    let start = NEXT.load(Ordering::Relaxed) % SPAN;
    for i in 0..TRIES {
        let port = candidate(start, i);
        match try_bind(port) {
            Try::Taken => {
                NEXT.store(
                    ((u32::from(start) + u32::from(i) + 1) % u32::from(SPAN)) as u16,
                    Ordering::Relaxed,
                );
                return Ok(Some(port));
            }
            Try::PassedOver => {}
            Try::Refused(status) => return Err(status),
        }
    }
    NEXT.store(((u32::from(start) + u32::from(TRIES)) % u32::from(SPAN)) as u16, Ordering::Relaxed);
    Ok(None)
}
