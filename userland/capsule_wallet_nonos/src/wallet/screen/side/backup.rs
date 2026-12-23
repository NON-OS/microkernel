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

//! The encrypted backup: what the file holds, the warning that nobody can
//! recover its password, the password typed twice, then the key being made
//! and the file checked, while the screen stays answering, and where it
//! was saved; then, when asked, the saved file opened once more with the
//! password typed anew.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::actions;
use super::field::{field, Field};
use super::frame::begin;
use super::notice::notice;
use crate::wallet::backup::Step;
use crate::wallet::look::ink::{DIM, SUB, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

const LEAD: &str = "A file of this wallet's recovery words, encrypted under a password you \
    choose, to keep somewhere other than this computer. It holds the words and nothing \
    else. Anyone with the file and the password has this wallet.";
const AGAIN: &str =
    "Type the password as you kept it. The file is read from the disk and opened with \
    it, and what it holds is compared with this wallet.";
const OPENED: &str =
    "The saved file was read from the disk and opened with the password you typed.";
const NOBODY: &str = "Without it the file cannot be opened, by you or by anyone. Write it \
    down, and keep it apart from the file.";

pub(super) fn dots(s: &str) -> String {
    s.chars().map(|_| '\u{2022}').collect()
}

pub fn backup(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let f = &state.backup;
    let again = matches!(f.step, Step::Retype | Step::Reopening | Step::Opens);
    let (title, lead) = match f.step {
        Step::Opens => ("The backup is good", OPENED),
        _ if again => ("Check the backup", AGAIN),
        _ => ("Encrypted backup", LEAD),
    };
    plain(fb, c.x, c.y, Kind::Title, title);
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, lead, SUB) + px(24);
    if !again {
        y = notice(fb, c.x, y, c.w, "Nobody can recover this password", NOBODY) + px(24);
    }
    let open = matches!(f.step, Step::Form | Step::Retype);
    if let Some(why) = f.said.or(match f.step {
        Step::Stopped(why) => Some(why),
        _ => None,
    }) {
        let end = notice(fb, c.x, y, c.w, if again { "It did not open" } else { "Not saved" }, why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    let (one, two) = (dots(&f.password), dots(&f.again));
    /* Once it is saved, or opened again, there is nothing left to type. */
    let shown = match f.step {
        Step::Saved | Step::Opens => 0,
        _ if again => 1,
        _ => 2,
    };
    let both = [("Password", &one), ("Password again", &two)];
    for (i, (name, value)) in both.iter().take(shown).enumerate() {
        let focused = open && f.focus == i as u8;
        let fld = Field {
            name,
            value,
            hint: if again { "" } else { "at least 12 characters" },
            tag: "",
            focused,
        };
        y = field(fb, c.x, y, c.w, &fld, Press::Field(i as u8)) + px(16);
    }
    let secs = (nonos_libc::mk_uptime_ms() - f.since_ms).max(0) / 1000;
    let now = match f.step {
        Step::Making => format!("Making the key on this computer, {secs} s so far. The rest of the wallet answers meanwhile."),
        Step::Checking => format!("Reading the file back and opening it once, {secs} s so far."),
        Step::Reopening => format!("Opening the saved file, {secs} s so far."),
        Step::Opens => String::from("This backup opens. It holds this wallet's words."),
        Step::Saved => format!(
            "Saved to {}. It was read back and opened before this was said.",
            core::str::from_utf8(nonos_backup::disk::PATH).unwrap_or("")
        ),
        _ => String::new(),
    };
    wrapped(
        fb,
        c.x,
        y + px(4),
        c.w,
        Kind::Body,
        &now,
        if matches!(f.step, Step::Saved | Step::Opens) { TEXT } else { DIM },
    );
    let ready = open && !f.password.is_empty() && !f.again.is_empty();
    let buttons: &[(&str, Style, Press)] = match f.step {
        Step::Form => {
            &[("Save backup", if ready { Style::Primary } else { Style::Off }, Press::Footer(0))]
        }
        Step::Retype => {
            let ready = if f.password.is_empty() { Style::Off } else { Style::Primary };
            &[("Check it", ready, Press::Footer(0)), ("Go back", Style::Plain, Press::Footer(1))]
        }
        Step::Reopening => &[("Check it", Style::Off, Press::Footer(0))],
        Step::Opens => &[("Done", Style::Primary, Press::Footer(1))],
        Step::Making | Step::Checking | Step::Dropped => {
            &[("Save backup", Style::Off, Press::Footer(0))]
        }
        Step::Saved => &[
            ("Check it now", Style::Primary, Press::Footer(3)),
            ("Done", Style::Plain, Press::Footer(1)),
        ],
        Step::Stopped(_) => &[("Try again", Style::Primary, Press::Footer(2))],
    };
    let keys: &[(&str, &str)] = match f.step {
        Step::Form => &[("Tab", "Next field"), ("Enter", "Save"), ("Esc", "Back")],
        Step::Retype => &[("Enter", "Check"), ("Esc", "Back")],
        _ => &[("Esc", "Back")],
    };
    actions(fb, c, buttons, keys);
}
