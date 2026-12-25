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

//! The label for a reading, never a number the kernel did not give.

use super::reading::{Ac, Battery, TimeLeft};
use super::time::short;

/// The longest label, "Battery reports an impossible value".
pub const LABEL_MAX: usize = 35;

pub const NO_BATTERY: &[u8] = b"No battery";

pub const UNAVAILABLE: &[u8] = b"Battery status unavailable";

/// A battery gave a value no battery has: said instead of a charge.
pub const IMPOSSIBLE: &[u8] = b"Battery reports an impossible value";

/// Said after a reading firmware says is charging.
pub const CHARGING: &[u8] = b" Charging";

/// Said after a reading that is not charging while the charger is in, so a
/// battery that is full or held by its firmware does not read as running on
/// itself.
pub const PLUGGED_IN: &[u8] = b" Plugged in";

/// Said after a reading on its battery while its rate has not held long
/// enough for a time left.
pub const CALCULATING: &[u8] = b" Calculating";

fn put(buf: &mut [u8; LABEL_MAX], at: usize, words: &[u8]) -> usize {
    buf[at..at + words.len()].copy_from_slice(words);
    at + words.len()
}

/// "57%", or "57% Charging", for a reading; "No battery", "Battery status
/// unavailable" or "Battery reports an impossible value" otherwise: never a
/// number the kernel did not give.
pub fn label(b: Battery, buf: &mut [u8; LABEL_MAX]) -> usize {
    let p = match b {
        Battery::None => return put(buf, 0, NO_BATTERY),
        Battery::Unavailable => return put(buf, 0, UNAVAILABLE),
        Battery::Impossible => return put(buf, 0, IMPOSSIBLE),
        Battery::Percent(p) | Battery::Charging(p) => p.min(100),
    };
    let mut n = 0;
    if p >= 100 {
        n = put(buf, 0, b"100");
    } else {
        if p >= 10 {
            buf[n] = b'0' + (p / 10) as u8;
            n += 1;
        }
        buf[n] = b'0' + (p % 10) as u8;
        n += 1;
    }
    n = put(buf, n, b"%");
    match b {
        Battery::Charging(_) => put(buf, n, CHARGING),
        _ => n,
    }
}

/// The bar's label: `label`, and " Plugged in" after a charge that is not
/// charging while the charger is in. On its battery, the time left once the
/// rate held ("57% 2 h 30 min left"), " Calculating" until then, and the
/// percent alone when firmware gives no rate. A machine with no battery says
/// "No battery" whatever the charger: never that it runs on a battery.
pub fn bar_label(b: Battery, ac: Ac, t: TimeLeft, buf: &mut [u8; LABEL_MAX]) -> usize {
    let n = label(b, buf);
    match (b, ac, t) {
        (Battery::Percent(_), Ac::Online, _) => put(buf, n, PLUGGED_IN),
        (Battery::Percent(_), _, TimeLeft::EmptyCalculating) => put(buf, n, CALCULATING),
        (Battery::Percent(_), _, TimeLeft::ToEmpty(m)) => {
            let at = put(buf, n, b" ");
            short(m, buf, at).map_or(n, |e| put(buf, e, b" left"))
        }
        _ => n,
    }
}
