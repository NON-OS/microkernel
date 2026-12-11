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

//! The tick: whatever the clocks say is due let out over the gateway link,
//! and how long the serve loop may wait for the next one.

use core::sync::atomic::Ordering;

use super::jobs::mark;
use super::queue::Frame;
use super::rate::profile;
use super::shared::{now_ns, random, say_minute, CLOCKS, QUEUE, SENT};
use super::step::{step, Step};
use super::{cover, done};
use crate::gateway_client;
use crate::mixnet::cover_clock::{Clocks, Tick};
use crate::protocol::E_CRYPTO;
use crate::state::TABLE;
use crate::{setup, trace};

/// Ticks handled in one turn of the serve loop at most, so a loop that was
/// held up catches up without starving the clients it serves.
const TICKS_PER_TURN: usize = 32;

/// Milliseconds the serve loop may wait before the next tick, at most `idle`.
pub fn wait_ms(idle: u64) -> u64 {
    match *CLOCKS.lock() {
        Some(c) => (c.next_ns().saturating_sub(now_ns()) / 1_000_000).min(idle),
        None => idle,
    }
}

/// When the next tick falls, in uptime milliseconds; zero before the clocks run.
pub fn next_tick_ms() -> u64 {
    CLOCKS.lock().map_or(0, |c| c.next_ns() / 1_000_000)
}

/// Let out whatever the clocks say is due. Nothing leaves without a link.
pub fn tick() {
    let Some(gateway) = TABLE.lock().gateway() else {
        *CLOCKS.lock() = None;
        return;
    };
    if !crate::server::connected() {
        *CLOCKS.lock() = None;
        return;
    }
    say_minute();
    let tcp_port = setup::tcp_port();
    let profile = profile();
    for _ in 0..TICKS_PER_TURN {
        let now = now_ns();
        let mut clocks = match *CLOCKS.lock() {
            Some(c) => c,
            None => Clocks::start(now, profile, random(), random()),
        };
        let write = |frame: &Frame| -> Result<(), u16> {
            let sealed;
            let bytes = match frame {
                Frame::Raw(raw) => raw.as_slice(),
                Frame::Sphinx(packet) => {
                    sealed = gateway_client::make_encrypted_blob(
                        gateway_client::KIND_FORWARD_SPHINX,
                        packet,
                    )
                    .map_err(|_| E_CRYPTO)?;
                    sealed.as_slice()
                }
            };
            gateway_client::send(tcp_port, gateway, bytes)
        };
        let outcome =
            step(now, profile, &mut clocks, &mut QUEUE.lock(), random(), cover::cover, write);
        *CLOCKS.lock() = Some(clocks);
        match outcome {
            Step::Idle => return,
            Step::Real { done } => {
                SENT[0].fetch_add(1, Ordering::Relaxed);
                if let Some((_, d)) = done {
                    done::finish(d);
                }
            }
            Step::Cover(Tick::Send) => {
                SENT[1].fetch_add(1, Ordering::Relaxed);
            }
            Step::Cover(Tick::Loop) => {
                SENT[2].fetch_add(1, Ordering::Relaxed);
            }
            Step::NoCover(Tick::Loop) => {
                trace::say(b"cover: no loop cover could be built, tick passed empty")
            }
            Step::NoCover(Tick::Send) => {
                trace::say(b"cover: no drop cover could be built, tick passed empty")
            }
            Step::Failed { code, dropped, owner } => {
                gateway_client::trace::fail(b"send", code);
                mark(dropped.iter().filter_map(|j| j.owner).chain(owner));
                *CLOCKS.lock() = None;
                crate::server::gateway_lost();
                return;
            }
        }
    }
}
