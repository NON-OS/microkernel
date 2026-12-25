/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The Wi-Fi page's live rows: the join in progress or its outcome, and
//! whether joins are remembered (the link's row is `live_link.rs`).

use nonos_wifi_client::{join_text, said_text, ConnectResult, LinkEnded};

use crate::settings::schema::rows::Tone;
use crate::settings::state::wifi::join_step::{join_step, step_note, step_value, stuck, JoinStep};
use crate::settings::state::wifi::pending::Work;
use crate::settings::state::{State, WifiConnect};

use super::net_signal::weak;
use super::valbuf::ValBuf;

#[path = "live_notice.rs"]
mod live_notice;

const PASS_STARS: usize = 32;

/// The passphrase being typed, masked; else what the last action did.
pub fn join(b: &mut ValBuf, state: &State) -> Tone {
    if state.wifi_pass.active {
        // Typed stars stay inside the 72-byte line with the hint after them.
        b.push_str("Passphrase: ");
        let typed = &state.wifi_pass.text.as_slice()[..state.wifi_pass.text.len.min(PASS_STARS)];
        if state.wifi_pass.shown {
            b.push_bytes(typed);
        } else {
            for _ in typed {
                b.push_str("*");
            }
        }
        b.push_str("_  Tab shows, Enter joins");
        return Tone::Warn;
    }
    match state.wifi.pending.work() {
        Some(Work::Scan) => {
            b.push_str("Scanning...");
            return Tone::Idle;
        }
        Some(Work::Join) if state.wifi.pending.is_out() => {
            let step = now_step(state).unwrap_or(JoinStep::Connecting);
            b.push_str(step_value(step));
            return if stuck(step) { Tone::Warn } else { Tone::Idle };
        }
        Some(Work::Join) => {
            b.push_str("Joining ");
            b.push_bytes(state.wifi.join_net.ssid());
            b.push_str("...");
            return Tone::Idle;
        }
        None => {}
    }
    if let Some(notice) = state.wifi.notice {
        live_notice::say(b, state, notice);
        return Tone::Idle;
    }
    match state.wifi_connect {
        WifiConnect::Idle => b.push_str("--"),
        WifiConnect::Connected if lost(state) => {
            b.push_str(NET_GONE);
            return Tone::Warn;
        }
        WifiConnect::Connected => match now_step(state) {
            Some(step) => {
                b.push_str(step_value(step));
                return match step {
                    _ if stuck(step) => Tone::Warn,
                    JoinStep::Connected => Tone::Ok,
                    _ => Tone::Idle,
                };
            }
            None => b.push_str(join_text(0)),
        },
        WifiConnect::Failed(_) => {
            b.push_str(NOT_JOINED);
            return Tone::Warn;
        }
    }
    Tone::Idle
}

/// The row's value for a failed join; why it failed is said under it, as
/// the reasons run longer than the value's room.
pub const NOT_JOINED: &str = "Not joined";

/// The row's value once the network joined has gone, and what is said
/// under it.
pub const NET_GONE: &str = "Network lost";
pub const NET_GONE_NOTE: &str = "Out of range or turned off; join again once it is back";
/// Said instead for a saved network, which is joined again on its own.
pub const NET_GONE_BACK: &str = "Out of range or turned off; it joins again once it is back";

/// The network joined has gone: the driver's link is down and ended on its
/// own (the access point left or went unheard), not by a leave. A driver
/// that rejoins it brings the row back to joined.
fn lost(state: &State) -> bool {
    state.wifi.link.as_ref().is_some_and(|l| !l.associated && l.ended == LinkEnded::Lost)
}

/// Why the last join failed, said under the row while the row shows it:
/// nothing typed, under way or said since.
pub fn join_note(state: &State) -> Option<&'static str> {
    if state.wifi_pass.active || state.wifi.notice.is_some() {
        return None;
    }
    if state.wifi.pending.work() == Some(Work::Join) && state.wifi.pending.is_out() {
        return now_step(state).and_then(step_note);
    }
    if state.wifi.pending.work().is_some() {
        return None;
    }
    match state.wifi_connect {
        WifiConnect::Failed(r) if r.code == NOT_HEARD && faint(state.wifi.join_net.signal) => {
            Some(WEAK_UNHEARD)
        }
        WifiConnect::Failed(r) => Some(failed_line(&r)),
        WifiConnect::Connected if lost(state) && state.wifi.rejoins() => Some(NET_GONE_BACK),
        WifiConnect::Connected if lost(state) => Some(NET_GONE_NOTE),
        WifiConnect::Connected => now_step(state).and_then(step_note),
        _ => None,
    }
}

/// The join's status for a network not heard on any channel.
const NOT_HEARD: i32 = -2;

/// Said for a network not heard when it was joined, that the scan before
/// heard only weakly: it is likely just out of reach.
pub const WEAK_UNHEARD: &str = "Not heard this time; its signal was weak, so move closer";

/// Heard, but weakly. A signal of 0 is a driver that gave none, which says
/// nothing of the distance.
fn faint(signal: u8) -> bool {
    signal > 0 && weak(signal)
}

/// The line a failed join shows. The access point's own code, or its
/// silence, says more than the join's status alone (a full access point,
/// one that never answered).
pub fn failed_line(r: &ConnectResult) -> &'static str {
    said_text(r).unwrap_or(join_text(r.code))
}

/// Remembering is offered only on a boot that keeps state.
pub fn remember(b: &mut ValBuf, state: &State) -> Tone {
    match (state.wifi.keeps, state.wifi.remember) {
        (false, _) => b.push_str("Off: this boot keeps nothing"),
        (true, true) => b.push_str("On"),
        (true, false) => b.push_str("Off"),
    }
    Tone::Idle
}

/// The step of the join from this page now (`state/wifi/join_step.rs`).
pub fn now_step(state: &State) -> Option<JoinStep> {
    let out = state.wifi.join_out_ms.filter(|_| state.wifi.pending.is_out());
    let joined = state.wifi.joined_ms.filter(|_| state.wifi_connect == WifiConnect::Connected);
    join_step(out, joined, &state.wifi_diag.net, nonos_libc::mk_uptime_ms())
}
