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

//! Removing the wallet: what stands in the way, or the proof that it can
//! be brought back; then what goes, what does not come back and what
//! stays, over a button that is held.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::{actions, top};
use super::backup::dots;
use super::field::{field, Field};
use super::frame::begin;
use super::notice::notice;
use crate::wallet::clock::now_s;
use crate::wallet::look::ink::{ROW_LINE, SOFT, SUB};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::{hold_button, rule, Style};
use crate::wallet::remove::unsettled::{standing, Standing};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::settings::words::{offered, METER, PUBLISH};
use crate::wallet::state::{State, WORDS_NONE};

const LEAD: &str = "This takes the wallet off this computer. The money stays where it is, and \
    the recovery words are then the only way back to it.";
const LEAD_KEY: &str = "This takes the wallet off this computer. The money stays where it is, \
    and the private key is then the only way back to it.";
const PROVE: &str = "First show that you can bring it back. Type the recovery words, or open \
    the backup file with its password.";
const PROVE_KEY: &str = "First show that you can bring it back. Type the private key.";
const SETTLE: &str = "Settle this first. It is looked at again each time this screen opens.";
const LOST: &str = "The list of what you sent and received, with what each payment was for, \
    who you paid and how much. The chain lists tokens again, not ETH you were sent. The list \
    of accounts: after a restore, accounts that were never used are not found.";
const LOST_ORDERS: &str = " The orders and refund addresses this wallet was watching.";
const STAYS: &str = "A backup file in /data, which opens with its password: copy it to another \
    place or delete it in Files.";
const STAYS_METER: &str = " The meter with its own key.";
const STAYS_SHIELD: &str = " The Shield's own sealed record.";
const STAYS_SIGNED: &str = " The record of listings you signed.";
const LIMIT: &str = "Payments are looked at for the whole wallet. The private pool is looked at \
    for the open account on this network alone.";

pub fn remove(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let r = &state.remove;
    let from_key = state.acct.words == WORDS_NONE;
    let now = standing(state, now_s());
    plain(fb, c.x, c.y, Kind::Title, "Remove this wallet");
    let mut y = c.y + line(Kind::Title) + px(6);
    let lead = if from_key { LEAD_KEY } else { LEAD };
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, lead, SUB) + px(24);
    if let Some(why) = r.said {
        let end = notice(fb, c.x, y, c.w, "Not removed", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    if !now.open.is_empty() {
        return refused(fb, c, y, &now);
    }
    if !r.proved {
        return prove(state, fb, c, y, from_key);
    }
    if !now.unread.is_empty() {
        y = notice(fb, c.x, y, c.w, "Not checked", &now.unread.join(" ")) + px(20);
    }
    let n = state.acct.list.len().max(1);
    let accounts = if n == 1 { String::from("its account") } else { format!("all {n} accounts") };
    let from = match from_key {
        true => format!("key of {accounts}"),
        false => format!("keys and words of {accounts} and of the Private side's own account"),
    };
    let goes = format!("The {from}, its history, and a backup that was begun and not finished.");
    let parts = [
        ("Goes from this computer", goes),
        ("Nobody can bring back", lost()),
        ("Stays here", stays()),
        ("What was checked", String::from(LIMIT)),
    ];
    for (name, body) in parts {
        plain(fb, c.x, y, Kind::Label, name);
        y += line(Kind::Label) + px(4);
        y += wrapped(fb, c.x, y, c.w, Kind::Body, &body, SOFT) + px(12);
        rule(fb, c.x, y, c.w, ROW_LINE);
        y += px(12);
    }
    crate::wallet::look::scroll::note(y);
    crate::wallet::look::scroll::close(fb, top(c).saturating_sub(px(12)));
    let share = crate::wallet::event::hold_sign::share(state, Press::Footer(0));
    let b = hold_button(fb, c.x, top(c), "Hold to remove the wallet", share, Style::Final);
    hits::put(Press::Footer(0), b);
    let rest = Rect::new(c.x + b.w + px(12), c.y, c.w.saturating_sub(b.w + px(12)), c.h);
    actions(fb, rest, &[("Keep it", Style::Plain, Press::Footer(1))], &[("Esc", "Back")]);
}

/// Orders and the meter are named only where their contracts are.
fn lost() -> String {
    let orders = if offered(METER) { LOST_ORDERS } else { "" };
    [LOST, orders].concat()
}

fn stays() -> String {
    let shield = crate::wallet::chain::NETWORKS.iter().any(|n| n.shield);
    let also =
        [(offered(METER), STAYS_METER), (shield, STAYS_SHIELD), (offered(PUBLISH), STAYS_SIGNED)];
    also.iter().filter(|a| a.0).fold(String::from(STAYS), |all, a| all + a.1)
}

fn refused(fb: &mut PaintBuffer, c: Rect, mut y: u32, now: &Standing) {
    y = notice(fb, c.x, y, c.w, "Not while something is unsettled", SETTLE) + px(20);
    for why in now.open.iter().chain(&now.unread) {
        y += wrapped(fb, c.x, y, c.w, Kind::Body, why, SOFT) + px(12);
        rule(fb, c.x, y, c.w, ROW_LINE);
        y += px(12);
    }
    crate::wallet::look::scroll::note(y);
    actions(fb, c, &[("Go back", Style::Plain, Press::Footer(1))], &[("Esc", "Back")]);
}

fn prove(state: &State, fb: &mut PaintBuffer, c: Rect, mut y: u32, from_key: bool) {
    let r = &state.remove;
    let ask = if from_key { PROVE_KEY } else { PROVE };
    y += wrapped(fb, c.x, y, c.w, Kind::Body, ask, SOFT) + px(20);
    /* Counted, not shown: how many words, or how many digits. */
    let (name, value) = match from_key {
        true => ("Private key", dots(&r.typed)),
        false => (
            "Recovery words",
            match r.typed.split(' ').filter(|w| !w.is_empty()).count() {
                0 => String::new(),
                1 => String::from("1 word typed"),
                n => format!("{n} words typed"),
            },
        ),
    };
    let f = Field { name, value: &value, hint: "", tag: "", focused: true };
    y = field(fb, c.x, y, c.w, &f, Press::Field(0)) + px(16);
    crate::wallet::look::scroll::note(y);
    let ready = if r.typed.is_empty() { Style::Off } else { Style::Primary };
    let check = ("Check", ready, Press::Footer(0));
    let file = ("Use the backup's password", Style::Plain, Press::Footer(2));
    let back = ("Go back", Style::Plain, Press::Footer(1));
    let (all, key) = ([check, file, back], [check, back]);
    let buttons: &[_] = if from_key { &key } else { &all };
    actions(fb, c, buttons, &[("Enter", "Check"), ("Esc", "Back")]);
}
