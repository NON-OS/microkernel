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

//! At the usual text size every row of every page keeps its words, whatever
//! is chosen in it or read for it: no label, note or value ends in an
//! ellipsis. At every text size every row of every page as it opens keeps
//! them too, wrapped in the height the walker gives it.

use nonos_audio_proto::{FLAG_HEADPHONE, FLAG_LINE_OUT, FLAG_PLUGGED, FLAG_SPEAKER, OUTPUT_READY};
use nonos_bt_proto::ops::*;
use nonos_policy_proto::enum_table;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::Rect;
use nonos_wifi_client::{ConnectResult, SavedError};
use settings_screen_proofs::bluetooth::panel::notice::done;
use settings_screen_proofs::bluetooth::panel::{refused, unreached, Reach, Request};
use settings_screen_proofs::settings::schema::blocks_for;
use settings_screen_proofs::settings::schema::rows::Row;
use settings_screen_proofs::settings::section::{Section, SECTIONS};
use settings_screen_proofs::settings::state::audio_output::AudioOutput;
use settings_screen_proofs::settings::state::clock::Clock;
use settings_screen_proofs::settings::state::nym_cover::NymCover;
use settings_screen_proofs::settings::state::wifi::answer::{STILL_OUT, WAITED};
use settings_screen_proofs::settings::state::wifi::kinds::WifiConnect;
use settings_screen_proofs::settings::state::wifi::refusal::{
    NOT_SCANNED, NO_DRIVER, RADIO_OFF, SWITCH_OFF,
};
use settings_screen_proofs::settings::state::wifi::step::{LOST, TIMED_OUT};
use settings_screen_proofs::settings::state::wifi::REMEMBERED;
use settings_screen_proofs::settings::state::{store_value, FieldValue, State};
use settings_screen_proofs::settings::ui::live_wifi::failed_line;
use settings_screen_proofs::settings::ui::metrics::metrics;
use settings_screen_proofs::settings::ui::row::whole;
use settings_screen_proofs::settings::ui::walk_metrics::row_h;

use crate::power::general;

/// The rows of the page `s` is on that lose words, named by card and place.
fn cut(s: &State) -> Vec<String> {
    let m = metrics();
    let w = s.win_w - m.sidebar_w - 2 * m.pane_pad_x;
    let at = |r| Rect { x: 0, y: 0, w, h: row_h(s, r) };
    let cards = blocks_for(s.section).iter();
    let rows = cards.flat_map(|b| b.rows.iter().enumerate().map(|(i, r)| (b.title, i, r)));
    rows.filter(|(.., r)| !whole(s, r, at(r))).map(|(t, i, _)| format!("{t}, row {i}")).collect()
}

pub fn no_row_is_cut_at_any_text_size() {
    let mut lost = Vec::new();
    for step in 0..text_scale::step_count() {
        for section in SECTIONS {
            let mut s = general(step);
            s.section = section;
            lost.extend(cut(&s).into_iter().map(|c| format!("text step {step}: {c}")));
        }
    }
    text_scale::set_steps(1);
    assert!(lost.is_empty(), "{lost:#?}");
}

/* The Displays card as read from a screen with no graphics card: the
 * Graphics row's long value wraps whole at every text size. */
pub fn the_graphics_row_is_whole_at_every_text_size() {
    let mut lost = Vec::new();
    for step in 0..text_scale::step_count() {
        let mut s = general(step);
        s.section = Section::Appearance;
        s.screens.read = true;
        (s.screens.shown.outputs, s.screens.shown.scale_q, s.screens.shown.no_gpu) = (1, 4, true);
        lost.extend(cut(&s).into_iter().map(|c| format!("text step {step}: {c}")));
    }
    text_scale::set_steps(1);
    assert!(lost.is_empty(), "{lost:#?}");
}

fn page(section: Section) -> State {
    let mut s = general(1);
    s.section = section;
    s
}

pub fn no_row_is_cut_at_the_usual_text_size() {
    let mut lost = Vec::new();
    for section in SECTIONS {
        lost.extend(cut(&page(section)));
        for row in blocks_for(section).iter().flat_map(|b| b.rows.iter()) {
            let Row::Field(f) = row else { continue };
            for v in 0..enum_table(*f).map_or(0, <[_]>::len) {
                let mut s = page(section);
                store_value(&mut s, *f, FieldValue::U8(v as u8));
                lost.extend(cut(&s).into_iter().map(|c| format!("{c}, choice {v}")));
            }
        }
    }
    for clock in [Clock::Unset, Clock::Wrong, Clock::Right] {
        lost.extend(cut(&State { clock, ..page(Section::Network) }));
    }
    let plays = [FLAG_PLUGGED, FLAG_SPEAKER | FLAG_HEADPHONE, FLAG_SPEAKER, FLAG_LINE_OUT, 0];
    let mut sounds = vec![AudioOutput::NoService];
    sounds.extend(plays.map(|flags| AudioOutput::Status { code: OUTPUT_READY, flags }));
    sounds.extend((1..9).map(|code| AudioOutput::Status { code, flags: 0 }));
    for audio_output in sounds {
        let s = State { audio_output, ..page(Section::Sound) };
        lost.extend(cut(&s).into_iter().map(|c| format!("{c}, {audio_output:?}")));
    }
    let rates = |profile| NymCover::Rates { profile, out_kib: 1999, in_kib: 1999 };
    for nym_cover in [NymCover::NoService, rates(0), rates(1)] {
        lost.extend(cut(&State { nym_cover, ..page(Section::Network) }));
    }
    let saved = [
        SavedError::NoStore,
        SavedError::NotKept,
        SavedError::NoTpm,
        SavedError::KeyFailed,
        SavedError::Unreadable,
        SavedError::Damaged,
        SavedError::NotSavable,
    ]
    .map(SavedError::text);
    // BootChanged names the kernel, firmware or Secure Boot change in full,
    // which this row cannot hold; it is the one notice still cut here.
    let said = [STILL_OUT, WAITED, LOST, TIMED_OUT, REMEMBERED, "Forgotten"];
    let wifi_refused = [NOT_SCANNED, NO_DRIVER, RADIO_OFF, SWITCH_OFF];
    for notice in said.into_iter().chain(wifi_refused).chain(saved) {
        let mut s = page(Section::Wifi);
        s.wifi.notice = Some(notice);
        lost.extend(cut(&s).into_iter().map(|c| format!("{c}, {notice:?}")));
    }
    let ops =
        [(OP_SCAN, &[1][..]), (OP_SCAN, &[0]), (OP_PAIR, &[]), (OP_FORGET, &[]), (OP_ANSWER, &[])];
    let did = ops.map(|(op, body)| done(&Request::new(op, body)));
    let refusals = [E_NOENT, E_IO, E_ACCES, E_BUSY, E_INVAL, -1].map(|e| refused(e));
    let gone = [Reach::NoService, Reach::NoAnswer].map(|r| unreached(r));
    let asked = ["No device is paired", "Type all six digits the device shows"];
    for notice in did.into_iter().chain(refusals).chain(gone).chain(asked) {
        let mut s = page(Section::Bluetooth);
        s.bt.notice = Some(notice);
        lost.extend(cut(&s).into_iter().map(|c| format!("{c}, {notice:?}")));
    }
    // A failed join says why under its row: each of the join's own codes,
    // the driver's that cannot join (-38) or did not answer (-101), and the
    // access point's reason for a refusal or a drop.
    let codes = (-20..0).chain([-38, -101]);
    let mut joins: Vec<_> =
        codes.map(|code| ConnectResult { code, ..Default::default() }).collect();
    for ap_code in 0..80 {
        joins.extend([-5, -6].map(|code| ConnectResult { code, ap_code, ..Default::default() }));
    }
    joins.push(ConnectResult { code: -6, sent: 3, ..Default::default() });
    for r in joins {
        let mut s = page(Section::Wifi);
        s.wifi_connect = WifiConnect::Failed(r);
        lost.extend(cut(&s).into_iter().map(|c| format!("{c}, {:?}", failed_line(&r))));
    }
    let mut s = page(Section::Wifi);
    s.wifi_connect = WifiConnect::Connected;
    s.wifi.link =
        crate::wifi_join::joined_then(false, nonos_wifi_client::LinkEnded::Lost).wifi.link;
    lost.extend(cut(&s).into_iter().map(|c| format!("{c}, the network lost")));
    assert!(lost.is_empty(), "{lost:#?}");
}
