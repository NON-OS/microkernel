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

//! How the network the window is on stands, as the address bar says it:
//! connecting, up, or stopped, from what the browser already heard of it.
//! That is the proxy's own word on how far its network has got, asked
//! while a page waits (heard.rs), and an open its proxy refused. Nothing
//! is asked for it: between loads the bar says what the last load learned.
//!
//! While it connects, the bar says for how long: from when the browser
//! first heard it connecting to when it last heard so, so the count stops
//! when nothing is asking rather than run on unheard.
//!
//! Pure but for the last standing of each network; the proofs hold it.

use alloc::format;
use alloc::string::String;
use spin::Mutex;

use super::choice::Network;
use super::status::{Heard, Progress};

/// How a network stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// Its proxy runs and its network is still being reached.
    Connecting,
    /// A stream can be opened now, or a page just came over it.
    Up,
    /// Its proxy is not running, or says its network is unavailable.
    Stopped,
}

/* The last standing heard of the mixnet and of Tor. */
static LAST: Mutex<[Option<Standing>; 2]> = Mutex::new([None, None]);

fn slot(net: Network) -> Option<usize> {
    match net {
        Network::Nym => Some(0),
        Network::Tor => Some(1),
        Network::Direct => None,
    }
}

/// What a status answer says of its network; None for a proxy too old to
/// say.
pub fn standing(heard: Heard) -> Option<Standing> {
    match heard {
        Heard::Known(Progress { unavailable: Some(_), .. }) => Some(Standing::Stopped),
        Heard::Known(p) if p.ready => Some(Standing::Up),
        Heard::Known(_) | Heard::Busy => Some(Standing::Connecting),
        Heard::Unknown => None,
    }
}

/* When each network was first heard connecting, and last heard so, in
 * uptime ms; 0 while it is not connecting. */
static SINCE: Mutex<[(i64, i64); 2]> = Mutex::new([(0, 0); 2]);

/// Keep `s` as how `net` stands; true when that changed it.
pub fn note(net: Network, s: Standing) -> bool {
    let Some(i) = slot(net) else { return false };
    let mut last = LAST.lock();
    let changed = last[i] != Some(s);
    last[i] = Some(s);
    if s != Standing::Connecting {
        SINCE.lock()[i] = (0, 0);
    }
    changed
}

/// Note that `net` was heard connecting at `now`; true when the whole
/// seconds the bar gives turned, so it is drawn again.
pub fn waited(net: Network, now: i64) -> bool {
    let Some(i) = slot(net).filter(|_| last(net) == Some(Standing::Connecting)) else {
        return false;
    };
    let mut since = SINCE.lock();
    let (from, heard) = since[i];
    let from = if from == 0 { now.max(1) } else { from };
    since[i] = (from, now);
    heard == 0 || (now - from) / 1000 != (heard - from) / 1000
}

/// For how many whole seconds `net` has been heard connecting; None
/// while it is not.
pub fn seconds(net: Network) -> Option<u64> {
    let i = slot(net).filter(|_| last(net) == Some(Standing::Connecting))?;
    let (from, heard) = SINCE.lock()[i];
    (from != 0).then(|| (heard.saturating_sub(from) / 1000) as u64)
}

/// What the bar says of `net` now, whole and short: for how long it has
/// been connecting, or the words of how it stands.
pub fn said(net: Network) -> Option<(String, String)> {
    let s = last(net)?;
    if s != Standing::Connecting {
        let (long, short) = words(net, Some(s))?;
        return Some((String::from(long), String::from(short)));
    }
    connecting(net, seconds(net))
}

/// The bar's words for `net` connecting for `secs` whole seconds, or just
/// begun.
pub fn connecting(net: Network, secs: Option<u64>) -> Option<(String, String)> {
    let (through, name) = match net {
        Network::Tor => ("Tor", "Tor"),
        Network::Nym => ("the mixnet", "Mixnet"),
        Network::Direct => return None,
    };
    Some(match secs {
        Some(s) => {
            (format!("Connecting through {through}\u{2026} {s} s"), format!("{name}\u{2026} {s} s"))
        }
        None => (format!("Connecting through {through}\u{2026}"), format!("{name}\u{2026}")),
    })
}

/// How `net` last stood, when anything was heard of it.
pub fn last(net: Network) -> Option<Standing> {
    slot(net).and_then(|i| LAST.lock()[i])
}

/// What the bar says of `net` standing as `s`, whole and short, with what
/// to do: None while it is up or nothing was heard, as the badge names it.
/// The badge, pressed, opens Settings, where the network is chosen.
pub fn words(net: Network, s: Option<Standing>) -> Option<(&'static str, &'static str)> {
    Some(match (net, s?) {
        (_, Standing::Up) | (Network::Direct, _) => return None,
        (Network::Tor, Standing::Connecting) => ("Connecting through Tor\u{2026}", "Tor\u{2026}"),
        (Network::Nym, Standing::Connecting) => {
            ("Connecting through the mixnet\u{2026}", "Mixnet\u{2026}")
        }
        (Network::Tor, Standing::Stopped) => {
            ("Tor stopped; press Tor to choose another network", "Tor stopped")
        }
        (Network::Nym, Standing::Stopped) => {
            ("The mixnet stopped; press Mixnet to choose another network", "Mixnet stopped")
        }
    })
}
