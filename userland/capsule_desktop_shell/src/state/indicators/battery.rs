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

use nonos_libc::mk_battery_state;

use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering::Relaxed;

use super::battery_text::{Ac, Battery, Steady, TimeLeft};

/// The battery, the charger and the time left, from one read of the same
/// word.
///
/// A charge that leapt is held back (battery_text/steady_charge.rs): the
/// reading is then not available, and no time is given, until it holds.
pub fn reading() -> (Battery, Ac, TimeLeft) {
    let rc = mk_battery_state();
    let (b, ac, t) = (Battery::from_state(rc), Ac::from_state(rc), TimeLeft::from_state(rc));
    match b.percent() {
        Some(p) if !believed(p) => (Battery::Unavailable, ac, TimeLeft::Idle),
        _ => (b, ac, t),
    }
}

/// The last charge believed and the one held back, kept between paints:
/// each a charge (bits 0-7, 0xFF none) and the read's time in ms (8-63).
static BELIEVED: AtomicU64 = AtomicU64::new(u64::MAX);
static HELD: AtomicU64 = AtomicU64::new(u64::MAX);

/// No charge believed or held: each desktop starts here (build_context.rs),
/// so a frame painted on the host for another machine does too.
pub fn forget() {
    BELIEVED.store(u64::MAX, Relaxed);
    HELD.store(u64::MAX, Relaxed);
}

fn believed(p: u32) -> bool {
    let unpack = |w: u64| (w & 0xFF != 0xFF).then_some(((w & 0xFF) as u32, w >> 8));
    let pack = |v: Option<(u32, u64)>| v.map_or(u64::MAX, |(p, at)| (at << 8) | u64::from(p));
    let mut s = Steady::from_parts(unpack(BELIEVED.load(Relaxed)), unpack(HELD.load(Relaxed)));
    let now = nonos_libc::mk_uptime_ms().max(0) as u64;
    let taken = s.take(p, now);
    let (b, h) = s.parts();
    BELIEVED.store(pack(b), Relaxed);
    HELD.store(pack(h), Relaxed);
    taken
}

/// What the bar's icons were said to show: network up and with no internet,
/// battery, charger, time left.
pub type StatusSaid = ((bool, bool), Battery, Ac, TimeLeft);

/// The machine's heat, which the ACPI service carries in the same word.
pub fn heat() -> super::heat_text::Heat {
    super::heat_text::Heat::from_state(mk_battery_state())
}
