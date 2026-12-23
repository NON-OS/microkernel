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

//! One screen at a time, each drawn whole on the Etna frame.

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::screen;
use crate::wallet::state::side::Side;
use crate::wallet::state::{
    State, VIEW_ACCOUNTS, VIEW_ACTIVITY, VIEW_BACKUP, VIEW_EXPORT, VIEW_IMPORT, VIEW_METER,
    VIEW_NOX, VIEW_PUBLISHER, VIEW_PURCHASE, VIEW_RECEIVE, VIEW_RECOVER, VIEW_REMOVE, VIEW_RESTORE,
    VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD,
};

pub fn paint(state: &State, fb: &mut PaintBuffer) {
    /* What the wallet said last, drawn by the frame above the status line. */
    crate::wallet::etna::notice::set(core::str::from_utf8(state.status).unwrap_or(""));
    screen::side::pinned::begin();
    if state.locked {
        screen::locked::locked(state, fb);
    } else if state.keys.backup_active {
        screen::backup::backup(state, fb);
    } else {
        screen_for(state, fb);
        crate::wallet::look::scroll::finish(fb);
    }
    if !screen::hits::complete() {
        fb.clear(0xff000000);
        fb.text(16, 16, b"Wallet controls unavailable: insufficient memory.", 0xffffffff);
        return;
    }
    if state.locked || state.keys.backup_active {
        return;
    }
    /* The hold under way, over a button that does not fill by itself. */
    if let Some((press, share)) = crate::wallet::event::hold_sign::bar(state) {
        let held = (0..screen::hits::count()).filter_map(screen::hits::nth);
        for (_, r) in held.filter(|(p, _)| *p == press) {
            crate::wallet::look::shapes::hold_bar(fb, r, share);
        }
    }
    /* The keyboard focus, around the control it is on, once a key moved it. */
    if state.focus.selected.is_some() && state.focus.view == state.view {
        let at = state.focus.at;
        if let Some((_, r)) =
            screen::hits::nth(at).filter(|(p, _)| Some(*p) == state.focus.selected)
        {
            let (x, y) = (r.x.saturating_sub(4), r.y.saturating_sub(4));
            fb.stroke_round(
                x,
                y,
                r.w.saturating_add(8),
                r.h.saturating_add(8),
                10,
                2,
                crate::wallet::etna::tokens::CYAN,
            );
        }
    }
}

fn screen_for(state: &State, fb: &mut PaintBuffer) {
    if state.vault.unfinished {
        return screen::side::unfinished::unfinished(state, fb);
    }
    match (state.view, state.acct.address_ready) {
        (VIEW_IMPORT | VIEW_RECOVER | VIEW_EXPORT, _) => screen::custody::show(state, fb),
        (VIEW_RESTORE, _) => screen::side::restore::restore(state, fb),
        (VIEW_SETTINGS, _) => screen::side::settings::settings(state, fb),
        (VIEW_ACCOUNTS, true) => screen::accounts::show(state, fb),
        (VIEW_METER, true) => screen::meter::show(state, fb),
        (VIEW_PUBLISHER, true) => screen::publisher::show(state, fb),
        (VIEW_PURCHASE, true) => screen::purchase::show(state, fb),
        (VIEW_RECEIVE, true) => screen::side::receive::receive(state, fb),
        (VIEW_SEND, true) => screen::pay::show(state, fb),
        (VIEW_SHIELD, true) => screen::shield::show::show(state, fb),
        (VIEW_NOX, true) => screen::stake::show(state, fb),
        (VIEW_ACTIVITY, true) => screen::side::activity::activity(state, fb),
        (VIEW_BACKUP, true) => screen::side::backup::backup(state, fb),
        (VIEW_REMOVE, true) => screen::side::remove::remove(state, fb),
        (_, true) => match state.side {
            Side::Private => screen::side::home_private::home_private(state, fb),
            Side::Ethereum => screen::side::home_public::home_public(state, fb),
        },
        (_, false) => screen::side::welcome::welcome(state, fb),
    }
}
