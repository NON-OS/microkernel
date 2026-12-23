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
//! Restoring from a backup file: the files that are here, the password of
//! the one picked, then the wallet it holds, named by its first address
//! and the day it was saved, asked about once.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_backup::job::Offer;
use nonos_toolkit::widgets::Rect;

use super::actions::actions;
use super::backup::dots;
use super::field::{field, Field};
use super::frame::begin;
use super::notice::notice;
use crate::wallet::backup::restore::{date, At, Standing};
use crate::wallet::backup::restore_calls::stands;
use crate::wallet::look::ink::{DIM, ROW_LINE, SOFT, SUB, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width, wrapped, wrapped_h};
use crate::wallet::look::shapes::{rule, Style};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::state::State;

const PICK: &str = "Pick the encrypted backup of the wallet to bring back. These are the files \
    ending in .nbak on this computer.";
const NONE: &str = "There is no backup file here. Copy yours to /data with Files, then look again.";
const LOCKED: &str = "The password this file was saved under. The file is opened by the keyring, \
    and its words are not shown.";
const FOUND: &str = "The file opened. This is the wallet in it: compare the address with one you \
    know before you restore it.";
const OPENED: &str = "The file opened with this password, and holds this wallet.";
const BESIDE: &str = "It could not be opened, and it stays as it is. The restored wallet works \
    until this computer is turned off; after that, restore it from this file again.";
const ANOTHER: &str = "A backup file never replaces an open wallet, so nothing was changed. The \
    file is good and can be restored on another computer.";
const UNREAD: &str = "A wallet may be stored on this computer and it has not been read yet. Wait \
    a moment, then press Restore it.";

pub fn restore(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let r = &state.restore;
    let (title, lead) = match r.at {
        At::Pick | At::Dropped => ("Restore from a backup file", PICK),
        At::Password | At::Opening => ("Open the backup file", LOCKED),
        At::Confirm(o) => match stands(state, &o) {
            Standing::Same | Standing::Another => ("The wallet in this file", OPENED),
            _ => ("Restore this wallet?", FOUND),
        },
    };
    plain(fb, c.x, c.y, Kind::Title, title);
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, lead, SUB) + px(24);
    if let Some(why) = r.said {
        let head = if matches!(r.at, At::Confirm(_)) { "Not restored" } else { "Not opened" };
        let end = notice(fb, c.x, y, c.w, head, why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    match r.at {
        At::Pick | At::Dropped => files(state, fb, c, y),
        At::Password | At::Opening => password(state, fb, c, y),
        At::Confirm(o) => confirm(state, fb, c, y, &o),
    }
}

fn files(state: &State, fb: &mut PaintBuffer, c: Rect, mut y: u32) {
    let r = &state.restore;
    if r.files.is_empty() && r.said.is_none() {
        y += wrapped(fb, c.x, y, c.w, Kind::Body, NONE, SOFT);
    }
    for (i, path) in r.files.iter().enumerate() {
        let w = c.w.saturating_sub(px(40));
        let h = wrapped_h(w, Kind::RowMono, path) + px(26);
        wrapped(fb, c.x, y + px(13), w, Kind::RowMono, path, TEXT);
        right(fb, c.x + c.w, y + px(13), Kind::Row, "\u{203a}", DIM);
        hits::put(Press::Row(i as u8), Rect::new(c.x, y, c.w, h));
        y += h;
        rule(fb, c.x, y, c.w, ROW_LINE);
    }
    crate::wallet::look::scroll::note(y);
    let buttons = [("Look again", Style::Plain, Press::Footer(2))];
    actions(fb, c, &buttons, &[("Tab", "Next file"), ("Enter", "Pick"), ("Esc", "Back")]);
}

fn password(state: &State, fb: &mut PaintBuffer, c: Rect, mut y: u32) {
    let r = &state.restore;
    let name = r.files.get(r.picked).map_or("", String::as_str);
    y = pair(fb, c, y, "File", name, Kind::RowMono);
    if let Some(h) = &r.head {
        y = pair(fb, c, y, "Saved on", &date(h.day), Kind::Row);
    }
    y += px(20);
    let open = r.at == At::Password;
    let dots = dots(&r.password);
    let fld = Field { name: "Password", value: &dots, hint: "", tag: "", focused: open };
    y = field(fb, c.x, y, c.w, &fld, Press::Field(0)) + px(16);
    if !open {
        let secs = (nonos_libc::mk_uptime_ms() - r.since_ms).max(0) / 1000;
        let now = format!("Making the key on this computer, {secs} s so far.");
        wrapped(fb, c.x, y, c.w, Kind::Body, &now, DIM);
    }
    let ready = if open && !r.password.is_empty() { Style::Primary } else { Style::Off };
    let buttons =
        [("Open it", ready, Press::Footer(0)), ("Go back", Style::Plain, Press::Footer(1))];
    actions(fb, c, &buttons, &[("Enter", "Open"), ("Esc", "Back")]);
}

fn confirm(state: &State, fb: &mut PaintBuffer, c: Rect, mut y: u32, o: &Offer) {
    let to = stands(state, o);
    y = pair(fb, c, y, "First address", &checksummed_text(&o.address), Kind::RowMono);
    y = pair(fb, c, y, "Saved on", &date(o.day), Kind::Row) + px(24);
    let said = match to {
        Standing::Free => None,
        Standing::Same => Some((
            "This wallet is already here",
            "Nothing was changed. This file \
            opens and holds the wallet open now.",
        )),
        Standing::Another => Some(("Another wallet is open here", ANOTHER)),
        Standing::Unread => Some(("Not read yet", UNREAD)),
        Standing::Beside => Some(("Another wallet is stored here", BESIDE)),
    };
    if let Some((head, body)) = said {
        notice(fb, c.x, y, c.w, head, body);
    }
    let yes = ("Restore it", Style::Primary, Press::Footer(0));
    let (no, done) = (
        ("Not this one", Style::Plain, Press::Footer(1)),
        ("Back to the files", Style::Primary, Press::Footer(1)),
    );
    let both = [yes, no];
    let buttons: &[(&str, Style, Press)] = match to {
        Standing::Same | Standing::Another => &[done],
        _ => &both,
    };
    actions(fb, c, buttons, &[("Esc", "Back")]);
}

/// A name and its value on a line, the value under it when both do not fit.
fn pair(fb: &mut PaintBuffer, c: Rect, y: u32, name: &str, value: &str, kind: Kind) -> u32 {
    let mut end = y + px(12);
    text(fb, c.x, end, Kind::Row, name, DIM);
    if width(Kind::Row, name) + px(24) + width(kind, value) <= c.w {
        right(fb, c.x + c.w, end, kind, value, TEXT);
        end += line(Kind::Row).max(line(kind));
    } else {
        end += line(Kind::Row);
        end += wrapped(fb, c.x, end, c.w, kind, value, TEXT);
    }
    end += px(12);
    rule(fb, c.x, end, c.w, ROW_LINE);
    end
}
