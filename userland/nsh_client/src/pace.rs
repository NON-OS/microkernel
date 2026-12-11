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

//! When the client sends, so that the timing and size of its frames say
//! as little as possible about the person typing (docs/nsh/nsh-v1-wire-pace.md).
//!
//! While someone types, and for `LINGER_MS` after the last key, the client
//! sends exactly one frame per tick: the keys typed since the last tick,
//! or a `KEEPALIVE` when there are none. Ticks fall every `TICK_MS` plus a
//! random `0..=JITTER_MS`, drawn afresh each time. Every such frame pads to
//! the smallest bucket, so an observer of the wire sees the same size at
//! the same cadence whether a key was pressed or not. More keys than the
//! smallest bucket holds (a paste) go at once, as a bulk frame.
//!
//! While nobody types, a `KEEPALIVE` goes every `IDLE_MS` plus a random
//! `0..=IDLE_JITTER_MS`, so a NAT on the path keeps the connection.

use alloc::vec::Vec;
use nsh_wire::pad::SMALL_BODY;

pub const TICK_MS: u64 = 15;
pub const JITTER_MS: u64 = 10;
pub const LINGER_MS: u64 = 3_000;
pub const IDLE_MS: u64 = 15_000;
pub const IDLE_JITTER_MS: u64 = 5_000;

/// What to send now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pace {
    Input(Vec<u8>),
    Keepalive,
}

pub struct Pacer {
    pending: Vec<u8>,
    /// Ticks run until this time; none run when it is past.
    interactive_until: u64,
    next_tick: u64,
    next_idle: u64,
}

impl Pacer {
    pub fn new(now_ms: u64, random: u32) -> Self {
        let next_idle = now_ms + IDLE_MS + u64::from(random) % (IDLE_JITTER_MS + 1);
        Pacer { pending: Vec::new(), interactive_until: 0, next_tick: 0, next_idle }
    }

    fn interactive(&self, now_ms: u64) -> bool {
        now_ms < self.interactive_until
    }

    /// Keys typed at `now_ms`. They wait for the next tick; the first key
    /// after a quiet spell starts the ticks at once.
    pub fn key(&mut self, bytes: &[u8], now_ms: u64) {
        if bytes.is_empty() {
            return;
        }
        if !self.interactive(now_ms) {
            self.next_tick = now_ms;
        }
        self.pending.extend_from_slice(bytes);
        self.interactive_until = now_ms + LINGER_MS;
    }

    /// Whether keys are waiting for a tick.
    pub fn holds_keys(&self) -> bool {
        !self.pending.is_empty()
    }

    /// The frame to send at `now_ms`, if one is due. `random` jitters the
    /// next tick; the caller draws it fresh for every call.
    pub fn due(&mut self, now_ms: u64, random: u32) -> Option<Pace> {
        if self.pending.len() > SMALL_BODY {
            return Some(Pace::Input(core::mem::take(&mut self.pending)));
        }
        if self.interactive(now_ms) || !self.pending.is_empty() {
            if now_ms < self.next_tick {
                return None;
            }
            self.next_tick = now_ms + TICK_MS + u64::from(random) % (JITTER_MS + 1);
            self.next_idle = now_ms + IDLE_MS + u64::from(random) % (IDLE_JITTER_MS + 1);
            return Some(match self.pending.is_empty() {
                true => Pace::Keepalive,
                false => Pace::Input(core::mem::take(&mut self.pending)),
            });
        }
        if now_ms < self.next_idle {
            return None;
        }
        self.next_idle = now_ms + IDLE_MS + u64::from(random) % (IDLE_JITTER_MS + 1);
        Some(Pace::Keepalive)
    }

    /// Every key still held, for a session about to close.
    pub fn flush(&mut self) -> Vec<u8> {
        core::mem::take(&mut self.pending)
    }

    /// When `due` should next be asked, at the latest.
    pub fn next_ms(&self, now_ms: u64) -> u64 {
        match self.interactive(now_ms) || !self.pending.is_empty() {
            true => self.next_tick,
            false => self.next_idle,
        }
    }
}
