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

use nonos_policy_proto::Field;

use crate::settings::schema::rows::{BtLive, Live, Tone};
use crate::settings::state::audio_output;
use crate::settings::state::clock;
use crate::settings::state::machine_key::said;
use crate::settings::state::nym_cover::{self, NymCover};
use crate::settings::state::power;
use crate::settings::state::power_radio;
use crate::settings::state::{cached_value, FieldValue, State};

use super::build_info::{ARCHITECTURE, GIT_SHA, TOOLCHAIN, VERSION};
use super::live_bt::bt;
use super::live_link::link;
use super::live_net::{adapter, addr, link_note, link_state};
use super::live_wifi::{join, join_note, remember};
use super::valbuf::ValBuf;

/// Format one live row's value, and the tone it should read in.
pub fn resolve(state: &State, live: Live) -> (ValBuf, Tone) {
    let mut b = ValBuf::new();
    let tone = match live {
        Live::LinkState => return link_state(state),
        Live::IpAddress => addr(&mut b, state, |l| l.ip),
        Live::Gateway => addr(&mut b, state, |l| l.gw),
        Live::Dns => addr(&mut b, state, |l| l.dns),
        Live::Adapter => adapter(&mut b, state),
        Live::Version => text(&mut b, VERSION.trim()),
        Live::Commit => text(&mut b, GIT_SHA),
        Live::Toolchain => text(&mut b, TOOLCHAIN),
        Live::Architecture => text(&mut b, ARCHITECTURE),
        Live::WifiLink => link(&mut b, state),
        Live::WifiJoin => join(&mut b, state),
        Live::WifiRemember => remember(&mut b, state),
        Live::Bt(which) => bt(&mut b, state, which),
        Live::MachineKey => {
            let (words, tone) = said(state.machine_key);
            b.push_str(words);
            tone
        }
        Live::Battery => {
            let (charge, words, tone) = power::battery_value(state.battery);
            if let Some(p) = charge {
                b.push_dec(u32::from(p));
            }
            b.push_str(words);
            tone
        }
        Live::PowerProfile => text(&mut b, power::PROFILE),
        Live::Sleep => text(&mut b, power::SLEEP),
        Live::Airplane => text(&mut b, power::AIRPLANE_VALUE),
        Live::Lid => text(&mut b, power::LID),
        Live::WifiSaving => {
            let (words, tone) = power_radio::wifi_saving(state.battery);
            b.push_str(words);
            tone
        }
        Live::BtSaving => {
            let (words, tone) = power_radio::bt_saving(state.battery);
            b.push_str(words);
            tone
        }
        Live::AudioOutput => {
            let (words, tone, _) = audio_output::said(state.audio_output);
            b.push_str(words);
            tone
        }
        Live::Clock => {
            let (words, tone, _) = clock::said(state.clock);
            b.push_str(words);
            tone
        }
        Live::NymCover => {
            let (words, _) = nym_cover::said(state.nym_cover);
            b.push_str(words);
            match state.nym_cover {
                NymCover::Rates { in_kib, .. } => {
                    b.push_dec(u32::from(in_kib));
                    b.push_str(" KiB/s in");
                    Tone::Idle
                }
                NymCover::NoService => Tone::Warn,
                NymCover::Unasked => Tone::Idle,
            }
        }
    };
    (b, tone)
}

/// The line under a live row's label, for what is too long for the value
/// column. The output device row always has one, so its height holds.
pub fn note(state: &State, live: Live) -> Option<&'static str> {
    match live {
        Live::AudioOutput => Some(audio_output::said(state.audio_output).2),
        Live::NymCover => Some(nym_cover::said(state.nym_cover).1),
        Live::Clock => Some(clock::note(state.clock, route_is_direct(state))),
        Live::LinkState => link_note(state),
        Live::WifiJoin => join_note(state),
        Live::Bt(BtLive::Failed) => super::live_bt_pair::failed_note(&state.bt),
        _ => None,
    }
}

fn text(b: &mut ValBuf, s: &str) -> Tone {
    b.push_str(s);
    Tone::Idle
}

/// Whether the default network is Direct, as the system takes the stored
/// byte; false while it is unread.
fn route_is_direct(state: &State) -> bool {
    match cached_value(state, Field::NetworkRoute) {
        FieldValue::U8(v) => nonos_route_choice::choice(Some(v)).choice.is_direct(),
        _ => false,
    }
}
