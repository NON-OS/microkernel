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

//! The system keys, which the input router hands only to the shell whatever
//! has focus: the volume keys set the master volume and say what plays, the
//! power key asks to power off, the lid darkens and wakes the screen, the
//! brightness keys step the focused output's panel, the sleep button says
//! NONOS does not sleep.

use crate::state::system_key::{system_key, SystemKey, SLEEP_NOT_SUPPORTED, SLEEP_SAID_LINE};
use crate::state::toast::TOAST_TEXT_MAX;
use crate::state::volume::{is_volume_notice, notice, said_line, speaker_after, SAID_LINE_MAX};
use crate::state::{Context, NotifyLevel};

/// Act on `code` if it is a system key, and say whether it was.
pub fn key(ctx: &mut Context, code: u32) -> bool {
    let Some(key) = system_key(code) else { return false };
    let now = crate::server::toast_clock::now();
    match key {
        SystemKey::Volume(key) => {
            let heard = crate::sound::volume_key(key);
            ctx.readings.volume = speaker_after(heard);
            let mut line = [0u8; TOAST_TEXT_MAX];
            let n = notice(heard, &mut line);
            // Info: the notice is the answer to the key, and an alert tone
            // over a volume change would be heard at the level just left.
            ctx.toasts.replace(&line[..n], NotifyLevel::Info, now, is_volume_notice);
            let mut said = [0u8; SAID_LINE_MAX];
            let m = said_line(&line[..n], &mut said);
            let _ = nonos_libc::slice::debug_held::debug_line_if_held(&said[..m]);
        }
        SystemKey::Power => super::power_off::ask(ctx),
        SystemKey::Lid(closed) => super::lid::key(ctx, closed),
        SystemKey::Brightness(up) => super::brightness_key::key(ctx, up),
        SystemKey::Sleep => {
            let said = |t: &[u8]| t == SLEEP_NOT_SUPPORTED;
            ctx.toasts.replace(SLEEP_NOT_SUPPORTED, NotifyLevel::Info, now, said);
            let _ = nonos_libc::slice::debug_held::debug_line_if_held(SLEEP_SAID_LINE);
        }
    }
    true
}
