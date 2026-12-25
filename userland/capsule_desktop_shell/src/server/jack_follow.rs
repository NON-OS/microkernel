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

//! Headphones plugged in or pulled out, said on the bar (state/volume/jack.rs
//! says when), and the master volume the bar's speaker shows while the
//! output plays: another app may have set it since the keys did. The service is asked once a tick while it answers, and let
//! be for a doubling gap after a read with no answer (state/quiet_gap.rs),
//! so a driver that stopped answering does not stall every tick.

use nonos_audio_proto::OUTPUT_NOT_ANSWERING;

use crate::render::sync_toast_layer;
use crate::state::toast::TOAST_TEXT_MAX;
use crate::state::volume::{is_jack_notice, jack_notice, jack_said_line, speaker, SAID_LINE_MAX};
use crate::state::{Context, NotifyLevel};

pub fn follow(ctx: &mut Context, now_ms: u64) {
    if !ctx.readings.jack_gap.due(now_ms) {
        return;
    }
    let reading = crate::sound::jack_reading().filter(|&(code, _)| code != OUTPUT_NOT_ANSWERING);
    let Some((code, flags)) = reading else {
        ctx.readings.jack_gap.missed(now_ms);
        ctx.readings.volume = None;
        return;
    };
    ctx.readings.jack_gap.answered();
    ctx.readings.volume = speaker(code, crate::sound::volume_reading);
    let Some(moved) = ctx.readings.jack.seen(code, flags) else { return };
    let mut line = [0u8; TOAST_TEXT_MAX];
    let n = jack_notice(moved, &mut line);
    let now = crate::server::toast_clock::now();
    ctx.toasts.replace(&line[..n], NotifyLevel::Info, now, is_jack_notice);
    sync_toast_layer(ctx);
    let mut said = [0u8; SAID_LINE_MAX];
    let m = jack_said_line(&line[..n], &mut said);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(&said[..m]);
}
