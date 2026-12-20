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

//! `agree`: the clock offset enough Roughtime servers agree on, or why there
//! is none. Each valid answer bounds the offset of the local clock to an
//! interval (`sample`): the server made its time somewhere between the send
//! and the receipt of the request, within its radius. A time is taken only
//! when at least `QUORUM` servers share a common offset (Marzullo), and the
//! offset they share is no wider than `MAX_SPREAD_MS`.
//!
//! Not a filter over one server: the caller gives one sample per server, and
//! three is the minimum RFC 10049 section 8.1 asks for, so
//! one server, or one path, that lies cannot move the clock on its own.

extern crate alloc;

use alloc::vec::Vec;

use crate::verify::Answer;

pub const QUORUM: usize = 3;

/// The widest offset interval taken, in milliseconds. A server that sets its
/// radius as section 5.2.5 asks, 3 s without leap second data, plus a round
/// trip through Tor of a few seconds, leaves the shared interval well under
/// this; wider means the servers or their paths are too far apart to trust.
pub const MAX_SPREAD_MS: i64 = 10_000;

/// The offset of the true time from the local clock, as an interval, in ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    pub lo_ms: i64,
    pub hi_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoQuorum {
    TooFew,
    Disagree,
    TooWide,
}

/// The interval an answer allows, from the local clock in ms at the send and
/// at the receipt of its request; none for times out of order or of range.
pub fn sample(a: Answer, sent_ms: i64, received_ms: i64) -> Option<Sample> {
    if received_ms < sent_ms {
        return None;
    }
    let midp = i64::try_from(a.midp).ok()?.checked_mul(1000)?;
    let radi = i64::from(a.radi) * 1000;
    let lo_ms = midp.checked_sub(radi)?.checked_sub(received_ms)?;
    let hi_ms = midp.checked_add(radi)?.checked_sub(sent_ms)?;
    Some(Sample { lo_ms, hi_ms })
}

/// The offset to set, in ms: the middle of the interval most samples share.
pub fn agree(samples: &[Sample]) -> Result<i64, NoQuorum> {
    if samples.len() < QUORUM {
        return Err(NoQuorum::TooFew);
    }
    // Starts sort before ends at the same value, so touching intervals agree.
    let mut edges: Vec<(i64, i32)> =
        samples.iter().flat_map(|s| [(s.lo_ms, -1), (s.hi_ms, 1)]).collect();
    edges.sort_unstable();
    let (mut count, mut best, mut lo, mut hi) = (0usize, 0usize, 0i64, 0i64);
    for (i, &(at, kind)) in edges.iter().enumerate() {
        if kind == -1 {
            count += 1;
            if count > best {
                (best, lo, hi) = (count, at, edges.get(i + 1).map_or(at, |e| e.0));
            }
        } else {
            count -= 1;
        }
    }
    if best < QUORUM {
        return Err(NoQuorum::Disagree);
    }
    if hi - lo > MAX_SPREAD_MS {
        return Err(NoQuorum::TooWide);
    }
    Ok(lo + (hi - lo) / 2)
}
