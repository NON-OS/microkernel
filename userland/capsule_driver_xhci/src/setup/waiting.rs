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
//! Controllers past the primary that did not come up at start (a Thunderbolt
//! controller powered down with nothing attached, say) are brought up again
//! on a growing rest while the primary is served, and join the multiplexer
//! once one attempt succeeds; none is given up. The primary is not served
//! while an attempt runs, so one that waited long on its controller earns a
//! rest in proportion.

use nonos_libc::Deadline;

/// The first rest after a failed attempt.
const FIRST_REST_MS: u64 = 1_000;
/// The longest rest between two attempts.
pub(crate) const LONGEST_REST_MS: u64 = 60_000;

/// The rest after `tries` failed attempts: doubling from a second, at most
/// a minute.
pub(crate) const fn rest_ms(tries: u32) -> u64 {
    let doubled = if tries > 6 { 6 } else { tries };
    let rest = FIRST_REST_MS << doubled;
    if rest > LONGEST_REST_MS {
        LONGEST_REST_MS
    } else {
        rest
    }
}

/// How many times longer than the attempt before it a rest is at least: the
/// primary's keyboard is held up a small part of the time, however long a
/// controller that hangs makes each attempt.
pub(crate) const REST_PER_ATTEMPT: u64 = 600;

/// The rest after `tries` failed attempts, the last of which took `took_ms`.
pub(crate) const fn rest_after(tries: u32, took_ms: u64) -> u64 {
    let (grown, earned) = (rest_ms(tries), took_ms.saturating_mul(REST_PER_ATTEMPT));
    if earned > grown {
        earned
    } else {
        grown
    }
}

/// A controller not up yet, and when it is tried next.
pub struct Waiting<D> {
    pub(crate) dev: D,
    pub(crate) tries: u32,
    pub(crate) due: Deadline,
}

impl<D> Waiting<D> {
    /// `dev`, which failed its attempt at start.
    pub fn after_start(dev: D) -> Self {
        Self { dev, tries: 1, due: Deadline::after_ms(rest_ms(1)) }
    }
}

/// One waiting controller whose rest is over tried once with `run`, timed by
/// `now_ms`: returned if it came up, else rested longer and put behind the
/// others, so the next pass tries the next one. One attempt a pass: each
/// holds the serve loop for the whole of its bring-up, and every due one in
/// a row held it for the sum, while each request waited in the inbox.
pub fn try_due<D, T, E>(
    waiting: &mut alloc::vec::Vec<Waiting<D>>,
    now_ms: impl Fn() -> u64,
    mut run: impl FnMut(&D) -> Result<T, E>,
) -> alloc::vec::Vec<T> {
    let mut up = alloc::vec::Vec::new();
    let Some(i) = waiting.iter().position(|w| w.due.expired()) else {
        return up;
    };
    let began = now_ms();
    match run(&waiting[i].dev) {
        Ok(t) => {
            up.push(t);
            waiting.remove(i);
        }
        Err(_) => {
            let mut w = waiting.remove(i);
            w.tries = w.tries.saturating_add(1);
            let took = now_ms().saturating_sub(began);
            w.due = Deadline::after_ms(rest_after(w.tries, took));
            waiting.push(w);
        }
    }
    up
}
