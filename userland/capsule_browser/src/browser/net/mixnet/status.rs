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

//! How far a proxy's network has got, as it says when asked.
//!
//! While net.anon bootstrapped, for minutes on a cold boot, the browser
//! showed "Connecting to" and then failed the page with "not connected yet".
//! Both proxies now answer a status ask (capsule_socks5 server/request.rs,
//! capsule_net_anon server/socks/frame.rs) with the step their network has
//! reached, and the status line says it while the page waits.
//!
//! The ask is one byte, 6, and touches no conversation. The answer is five:
//! 3, the format version 1, whether a stream can be opened now, the step,
//! and the number of steps. net.socks5 adds a sixth: how many exits it has
//! walked away from this session because they did not answer. A proxy older than the ask answers it as
//! something else (a reset of stream 0, or a close), which reads here as no
//! answer at all; nothing else changes for it.
//!
//! Pure; the proofs hold it.

use alloc::format;
use alloc::string::String;

use super::choice::Network;

/// The status ask.
pub const STATUS_ASK: u8 = 6;

/// The marker of a status answer.
const STATUS: u8 = 3;

/// The first format, which both proxies speak.
const VERSION: u8 = 1;

/// net.anon's format 2: format 1 then whether Tor is available (0 starting,
/// 1 up, 2 unavailable) and why not (capsule_net_anon manager/availability_rule.rs).
const VERSION_AVAILABLE: u8 = 2;

/// net.anon's reason for a machine with no link, or a link with no address:
/// every connect it tried was refused before it left (Why::NetworkDown).
pub const NETWORK_DOWN: u8 = 1;

/// What a page and the status line say then: no network, and what to do.
pub const NO_NETWORK: &str = "No network: connect a cable or join Wi-Fi in Settings.";

/// More steps than either proxy counts is not an answer.
const STEPS_MAX: u8 = 8;

/// How far a network has got.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Progress {
    pub ready: bool,
    pub step: u8,
    pub steps: u8,
    /// Exits net.socks5 walked away from this session for silence, when it
    /// says; net.anon does not.
    pub silent: Option<u8>,
    /// The reason the network is unavailable, when its proxy says it is.
    /// A page then fails at once instead of waiting out its bound.
    pub unavailable: Option<u8>,
}

/// What asking a proxy how far it has got came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// It said.
    Known(Progress),
    /// It did not answer in the wait: it is in a long call of its own, as
    /// net.socks5 is while it opens its mixnet session.
    Busy,
    /// It answered with something else: a proxy older than the ask.
    Unknown,
}

/// The status answer in `raw`, or `None` for bytes that are not one.
pub fn read(raw: &[u8]) -> Option<Progress> {
    let (head, silent, unavailable) = match raw {
        [_, VERSION, _, _, _] => (raw, None, None),
        [_, VERSION, _, _, _, silent] => (&raw[..5], Some(*silent), None),
        [_, VERSION_AVAILABLE, _, _, _, available, why] => {
            let unavailable = match (available, why) {
                (0 | 1, 0) => None,
                (2, 1..=u8::MAX) => Some(*why),
                _ => return None,
            };
            (&raw[..5], None, unavailable)
        }
        _ => return None,
    };
    let &[STATUS, _, ready, step, steps] = head else { return None };
    let sane = ready <= 1 && (1..=STEPS_MAX).contains(&steps) && (1..=steps).contains(&step);
    sane.then_some(Progress { ready: ready == 1, step, steps, silent, unavailable })
}

/// The status line's words for a network that is not ready, or `None` when
/// it said nothing that helps: ready, or not asked, or too old to say.
pub fn still(net: Network, heard: Option<Heard>) -> Option<String> {
    match heard? {
        Heard::Known(Progress { unavailable: Some(NETWORK_DOWN), .. }) => {
            Some(String::from(NO_NETWORK))
        }
        Heard::Known(Progress { unavailable: Some(why), .. }) => {
            Some(format!("{} is unavailable: {}", name(net), unavailable_because(why)))
        }
        /* An exit did not answer and net.socks5 walked on to the next. */
        Heard::Known(p) if net == Network::Nym && p.step == 3 => {
            Some(format!("Nym: exit did not answer, trying another ({})", p.silent.unwrap_or(1)))
        }
        Heard::Known(p) if !p.ready => Some(format!(
            "{} is still {} (step {} of {})",
            name(net),
            doing(net, p.step),
            p.step,
            p.steps
        )),
        Heard::Busy if net == Network::Nym => {
            Some(String::from("net.socks5 is busy, most likely opening its mixnet session"))
        }
        Heard::Busy => Some(format!("{} is busy and has not answered yet", name(net))),
        Heard::Known(_) | Heard::Unknown => None,
    }
}

#[path = "status_words.rs"]
mod words;
pub use words::unavailable_because;
use words::{doing, name};
