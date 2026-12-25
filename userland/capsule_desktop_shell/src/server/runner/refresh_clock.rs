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

use nonos_libc::mk_uptime_ms;

use crate::compositor_client::push_damage_commit;
use crate::render::layout::menubar_height;
use crate::render::{paint_chrome_in, Changed};
use crate::server::lock::band::band;
use crate::state::indicators::{net, net_reach, notify_gate, policy, timezone};
use crate::state::{Context, NotifyLevel};

pub(super) fn refresh_clock(ctx: &mut Context) {
    let before = (ctx.toasts.generation(), ctx.width, ctx.height);
    let policy_ok = read_policy(ctx);
    crate::sound::service(policy_ok);
    let net_now = net::online();
    if net_now && !ctx.readings.net_was_online && notify_gate::shows(NotifyLevel::Info) {
        ctx.toasts.push(b"network connected", NotifyLevel::Info, crate::server::toast_clock::now());
    }
    ctx.readings.net_was_online = net_now;
    ctx.readings.net_no_internet = net_now && net_reach::no_internet();
    super::say_status::say_status(ctx);
    hot_notice(ctx);
    safe_notice(ctx);
    crate::server::handlers::lid::tell(ctx);
    // paint_chrome redraws the whole overlay backing, but only the top bar's
    // pixels actually change each second. Damage just that strip, and show
    // the new backing with just that strip changed (render/chrome/show.rs): a
    // full-screen damage every tick would make the compositor recomposite
    // every layer, including any open app window, which is what made the
    // desktop hitch. While locked the curtain covers the bar and the time is
    // drawn in the middle, so the band from the time to the count down is
    // what changed (server/lock/band.rs). A toast this tick raised,
    // or a new screen size, changes more, and the frame is shown whole then.
    // The clock shows minutes, so most ticks draw the frame on screen again:
    // then nothing is shown or committed, and an idle desktop composes
    // nothing (render/whole_frame.rs).
    let same = before == (ctx.toasts.generation(), ctx.width, ctx.height);
    let r = if ctx.lock.screen.covers() { band(ctx) } else { (0, 0, ctx.width, menubar_height()) };
    let changed = if same { Changed::Part(r.0, r.1, r.2, r.3) } else { Changed::Whole };
    // A frame the compositor took was damaged by its own present or submit.
    for &(x, y, w, h) in paint_chrome_in(ctx, changed).owed().of(&[r]) {
        let rid = ctx.issue_request_id();
        let _ = push_damage_commit(ctx.ports.compositor_port, rid, x, y, w, h);
    }
}

/// The notice once the machine turns hot (state/indicators/heat_text.rs).
fn hot_notice(ctx: &mut Context) {
    use crate::state::indicators::heat_text::{says_hot, Heat, NOTICE};
    let hot = crate::state::indicators::battery::heat() != Heat::Cool;
    if says_hot(ctx.readings.was_hot, hot) && notify_gate::shows(NotifyLevel::Warn) {
        let now = crate::server::toast_clock::now();
        ctx.toasts.replace(NOTICE, NotifyLevel::Warn, now, |t| t == NOTICE);
    }
    ctx.readings.was_hot = Some(hot);
}

/// The notice once a display is on a safe mode (state/display_safe.rs); a
/// tick the compositor does not answer keeps what it said last.
fn safe_notice(ctx: &mut Context) {
    use crate::state::display_safe::{says_safe, NOTICE};
    let rid = ctx.issue_request_id();
    let port = ctx.ports.compositor_port;
    let Some(now) = crate::compositor_client::output_safe::output_safe(port, rid) else { return };
    if says_safe(ctx.readings.was_safe, now) && notify_gate::shows(NotifyLevel::Warn) {
        let at = crate::server::toast_clock::now();
        ctx.toasts.replace(NOTICE, NotifyLevel::Warn, at, |t| t == NOTICE);
    }
    ctx.readings.was_safe = Some(now);
}

/*
 * The settings the clock and the notifications follow, read while the policy
 * store answers. The clock format is read first: when that gets no answer the
 * others would wait out their timeouts too, so none is asked until the gap
 * (state/quiet_gap.rs) has passed, and the menu bar keeps the values it had.
 * True when the store answered this tick, so the sound levels may be read.
 */
fn read_policy(ctx: &mut Context) -> bool {
    let now = mk_uptime_ms().max(0) as u64;
    if !ctx.readings.policy_gap.due(now) {
        return false;
    }
    match policy::clock_24h(&mut ctx.ports.policy_port) {
        policy::Read::Absent => false,
        policy::Read::Silent => {
            ctx.readings.policy_gap.missed(now);
            false
        }
        policy::Read::Answered(v) => {
            ctx.readings.policy_gap.answered();
            if let Some(v) = v {
                ctx.readings.clock_24h = v;
            }
            notify_gate::follow(ctx.ports.policy_port);
            crate::state::indicators::airplane::follow(ctx.ports.policy_port);
            if let Some(v) = timezone::timezone(ctx.ports.policy_port) {
                ctx.readings.tz_hours = v;
            }
            crate::server::display_replay::replay(ctx);
            true
        }
    }
}
