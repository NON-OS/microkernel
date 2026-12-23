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

//! The accounts screen drawn: its lead, what the look for further ones
//! says, one row per account, Add account and the look's button.

/*
 * 10  ACCOUNTS: every account of this phrase in use here, the open one
 * marked. They are accounts of the same recovery words, so any
 * Ethereum wallet restored from them shows the same addresses in the same
 * order. Opening one moves every screen, signature and shield to it.
 */

use alloc::string::String;
use alloc::vec::Vec;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::super::hits::{self, Press};
use super::super::page::{edges, lead};
use crate::wallet::accounts::file::MAX_ACCOUNTS;
use crate::wallet::accounts::scan_said;
use crate::wallet::etna::backdrop::Backdrop;
use crate::wallet::etna::frame::{begin, end};
use crate::wallet::etna::frame_spec::FrameSpec;
use crate::wallet::etna::parts::action::Weight;
use crate::wallet::etna::parts::quiet::quiet_group;
use crate::wallet::etna::tokens::{GAP, TEXT_3};
use crate::wallet::etna::wrap::wrapped;
use crate::wallet::etna::Role;
use crate::wallet::state::{State, WORDS_NONE};

const LEAD: &str = "Every account here comes from the same recovery words, numbered as \
     every Ethereum wallet numbers them. Open one to send, receive, stake and shield from it. \
     Whether a public key was shown before a restore is unknown.";

pub fn show(state: &State, fb: &mut PaintBuffer) {
    hits::clear();
    let status = super::super::status::parts(state);
    let room = state.acct.list.len() < MAX_ACCOUNTS as usize;
    let words = state.acct.words != WORDS_NONE;
    let look = scan_said::button(state);
    let footer = [("Add account", Weight::Primary, room), (look, Weight::Secondary, words)];
    let spec = FrameSpec {
        number: "10",
        title: "Accounts",
        back: true,
        /* What a look says takes the room of the picture. */
        backdrop: state.acct.scan.is_none().then_some(Backdrop::Settings),
        failure: state.failure,
        footer: &footer,
        status: &status,
        scroll: state.scroll,
    };
    let mut l = begin(fb, &spec);
    let c = l.content;
    let mut y = lead(fb, c, LEAD);
    /* Over the list, so that a full one does not hide it. */
    for said in scan_said::lines(state) {
        let used = wrapped(fb, c.x as i32, y as i32, c.w as i32, Role::Lead, &said, TEXT_3);
        y += used as u32 + GAP / 2;
    }
    if state.acct.scan.is_some() {
        y += GAP / 2;
    }
    let labels: Vec<String> = super::label::labels(state);
    let rows: Vec<(&str, bool)> = labels.iter().map(|t| (t.as_str(), true)).collect();
    let mut at = [Rect::new(0, 0, 0, 0); MAX_ACCOUNTS as usize];
    y += quiet_group(fb, c.x, y, c.w, &rows, &mut at[..rows.len()]);
    for (i, r) in at.iter().take(rows.len()).enumerate() {
        hits::put(Press::Row(i as u8), *r);
    }
    hits::reach(y, state.scroll, l.content_bottom);
    end(fb, &spec, &mut l);
    edges(&l, &[room, words]);
}
