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

//! What a tooltip or a screen reader says for the bar's battery and network
//! icons: one plain line each, never longer than `SPOKEN_MAX`, never a number
//! the kernel did not give. The drawn labels (`label`) stay as they are.

use super::label::IMPOSSIBLE;
use super::reading::{Ac, Battery, TimeLeft};
use super::time;

/// The longest line a tooltip holds.
pub const SPOKEN_MAX: usize = 72;

/// At or below this charge, with no charger, the battery is low.
pub const LOW_PERCENT: u32 = 10;

pub const NET_ONLINE: &[u8] = b"Network: connected";
pub const NET_OFFLINE: &[u8] = b"Network: not connected; open Settings, Network to see why";
/// Bound, but nothing past the network answers: no way out, or a sign-in
/// page answering for every site.
pub const NET_NO_INTERNET: &[u8] = b"Network: connected, but no internet";

/// The network icon's line.
pub fn net_spoken(online: bool, no_internet: bool) -> &'static [u8] {
    match (online, no_internet) {
        (true, true) => NET_NO_INTERNET,
        (true, false) => NET_ONLINE,
        (false, _) => NET_OFFLINE,
    }
}

fn put(buf: &mut [u8; SPOKEN_MAX], at: usize, words: &[u8]) -> usize {
    buf[at..at + words.len()].copy_from_slice(words);
    at + words.len()
}

fn percent(buf: &mut [u8; SPOKEN_MAX], p: u32) -> usize {
    let mut n = put(buf, 0, b"Battery ");
    if p >= 100 {
        n = put(buf, n, b"100");
    } else {
        if p >= 10 {
            buf[n] = b'0' + (p / 10) as u8;
            n += 1;
        }
        buf[n] = b'0' + (p % 10) as u8;
        n += 1;
    }
    put(buf, n, b"%")
}

/// Whether the battery is low and no charger is in: what the line ends
/// "low: plug in the charger" for, and the lock screen says in its warning
/// colour.
pub fn battery_low(b: Battery, ac: Ac) -> bool {
    matches!(b, Battery::Percent(p) if p <= LOW_PERCENT && ac != Ac::Online)
}

/// The battery icon's line, from the reading, what firmware says of the
/// charger and the time left: "Battery 57%, about 1 hour 40 minutes left",
/// "Battery 57%, time left unknown", "Battery 57%, calculating the time
/// left", "Battery 8%, about 25 minutes left,
/// low: plug in the charger", "Battery 57%, charging, full in about 40
/// minutes", "Battery 57%, charging, time to full unknown", "Battery 100%,
/// full", "Battery 57%, plugged in, not charging", "No battery" or "Battery
/// status unavailable". A time is rounded (`time`), and one past a day is
/// unknown.
pub fn battery_spoken(b: Battery, ac: Ac, t: TimeLeft, buf: &mut [u8; SPOKEN_MAX]) -> usize {
    let (p, charging) = match b {
        Battery::None => return put(buf, 0, b"No battery"),
        Battery::Unavailable => return put(buf, 0, b"Battery status unavailable"),
        Battery::Impossible => return put(buf, 0, IMPOSSIBLE),
        Battery::Percent(p) => (p.min(100), false),
        Battery::Charging(p) => (p.min(100), true),
    };
    let n = percent(buf, p);
    let plugged = charging || ac == Ac::Online;
    match (p >= 100, plugged, charging) {
        (true, true, _) => put(buf, n, b", full"),
        (false, _, true) => {
            let n = put(buf, n, b", charging");
            match t {
                TimeLeft::ToFull(m) => {
                    let at = put(buf, n, b", full in ");
                    time::words(m, buf, at)
                        .unwrap_or_else(|| put(buf, n, b", time to full unknown"))
                }
                TimeLeft::FullUnknown => put(buf, n, b", time to full unknown"),
                TimeLeft::FullCalculating => put(buf, n, b", calculating the time to full"),
                _ => n,
            }
        }
        (false, true, false) => put(buf, n, b", plugged in, not charging"),
        _ => {
            let n = match t {
                TimeLeft::ToEmpty(m) => {
                    let at = put(buf, n, b", ");
                    match time::words(m, buf, at) {
                        Some(e) => put(buf, e, b" left"),
                        None => put(buf, n, b", time left unknown"),
                    }
                }
                TimeLeft::EmptyUnknown => put(buf, n, b", time left unknown"),
                TimeLeft::EmptyCalculating => put(buf, n, b", calculating the time left"),
                _ => n,
            };
            if battery_low(b, ac) {
                put(buf, n, b", low: plug in the charger")
            } else {
                n
            }
        }
    }
}
