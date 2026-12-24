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
//! The Network page's address row: where the wired card's address came from
//! What the Network page says to a screen reader, in words and never in
//! colour: each row as one line, its label and then its state, in the order
//! the page shows them; and the control under the cursor with the keys that
//! change it and where it stands among the controls. A value not read yet is
//! said so, and a warning carries the line under its label, which says why.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::log_line::{say as log, Line};
use nonos_policy_proto::apps::routes::{route_of, LABELS};
use nonos_policy_proto::apps::OPTIONAL;
use nonos_policy_proto::{kind_of, label_of, Field, KIND_BOOL, KIND_STR};

use crate::settings::event::app_route::routes;
use crate::settings::schema::rows::{Live, Row, Tone};
use crate::settings::schema::{blocks_for, field_count, read_only, Slot};
use crate::settings::state::route_offer::route_taken;
use crate::settings::state::status::StatusKind;
use crate::settings::state::{cached_value, current_slot, FieldValue, State};
use crate::wifi::station::said as station_said;

use super::app_route_row::summary;
use super::bytes::as_str;
use super::control_str::bool_text;
use super::control_value::{choice_text, u64_text};
use super::live_value::{note, resolve};
use super::station_row::LABEL as STATION;

/// What a value not yet read from the policy store is said as.
pub const UNREAD: &str = "not read yet";

/// What the row a passphrase is being typed on is said as.
pub const TYPING: &str = "a passphrase is being typed";

/// Every row of the open page that says something, one line each.
pub fn page_lines(state: &State) -> Vec<String> {
    let mut lines = Vec::new();
    for b in blocks_for(state.section) {
        for r in b.rows {
            row_lines(state, r, &mut lines);
        }
    }
    lines
}

fn row_lines(state: &State, r: &Row, out: &mut Vec<String>) {
    match r {
        Row::Field(f) => out.push(format!("{}: {}", as_str(label_of(*f)), field_words(state, *f))),
        Row::AppRoutes => {
            for i in 0..OPTIONAL.len() {
                out.push(app_line(state, i as u8));
            }
        }
        Row::Live(label, live) => {
            out.push(live_line(state, label, *live));
        }
        Row::Station => {
            if let Some((value, why)) = state.wifi_diag.station.and_then(station_said) {
                out.push(with_why(format!("{STATION}: {value}"), why));
            }
        }
        _ => {}
    }
}

fn with_why(line: String, why: Option<&str>) -> String {
    match why {
        Some(w) => format!("{line}. {w}"),
        None => line,
    }
}

/// The state of field `f` in words.
fn field_words(state: &State, f: Field) -> String {
    let value = cached_value(state, f);
    match value {
        FieldValue::Unknown => String::from(UNREAD),
        FieldValue::U8(v) if f == Field::NetworkRoute && route_taken(v) != v => {
            let shown = choice_text(f, value).map(|b| String::from(b.as_str())).unwrap_or_default();
            format!("{shown}, as the choice stored is not in this build")
        }
        FieldValue::U64(r) if f == Field::AppRoutes => summary(r),
        FieldValue::U64(_) => u64_text(f, value),
        FieldValue::Bool(_) => String::from(bool_text(value)),
        _ => choice_text(f, value)
            .map(|b| String::from(b.as_str()))
            .unwrap_or_else(|| String::from(UNREAD)),
    }
}

fn app_line(state: &State, i: u8) -> String {
    let Some(app) = OPTIONAL.get(i as usize) else { return String::new() };
    let route = routes(state).map_or(UNREAD, |r| as_str(LABELS[route_of(r, app.bit) as usize]));
    format!("{}: {route}", as_str(app.name))
}

/// The control under the cursor: what it is and its state, the keys that
/// change it, and its place among the controls of the page.
pub fn focused_line(state: &State) -> Option<String> {
    let slot = current_slot(state)?;
    let (said, keys) = match slot {
        Slot::Field(f) => {
            (format!("{}: {}", as_str(label_of(f)), field_words(state, f)), keys_of(f))
        }
        Slot::AppRoute(i) => (app_line(state, i), "Left, Right or Enter choose its network"),
        _ => return None,
    };
    let at = state.cursor[state.section.index()] + 1;
    Some(format!("{said}. {keys}. {at} of {}", field_count(state.section)))
}

fn keys_of(f: Field) -> &'static str {
    if f == Field::AppRoutes {
        return "Enter puts every app on the default";
    }
    if read_only(f) {
        return "Set by the system";
    }
    match kind_of(f) {
        KIND_BOOL => "Enter turns it on or off",
        KIND_STR => "Enter edits it",
        _ => "Left and Right choose",
    }
}

/// The words of the status line, the outcome of the last change: what was
/// done, or what was refused and why.
pub fn status_line(state: &State) -> Option<String> {
    let words = as_str(state.status.as_slice());
    match state.status.kind {
        StatusKind::Idle => None,
        StatusKind::Ok => Some(format!("Done: {words}")),
        // "Not saved: ..." says itself what was refused.
        StatusKind::Error if words.starts_with("Not ") => Some(String::from(words)),
        StatusKind::Error => Some(format!("Refused: {words}")),
    }
}

/// The Connection row, said again when the link changes while the page is
/// open.
pub fn connection_line(state: &State) -> String {
    live_line(state, "Connection", Live::LinkState)
}

/// A live row: its value, "not read yet" for the dash the page shows before
/// it is asked, and the line under it when it warns or was not read.
fn live_line(state: &State, label: &str, live: Live) -> String {
    // The row the passphrase is typed on is said by what it is, never by
    // what it shows: the passphrase, or as many stars as it has letters.
    if matches!(live, Live::WifiJoin) && state.wifi_pass.active {
        return format!("{label}: {TYPING}");
    }
    let (value, tone) = resolve(state, live);
    let unread = value.as_str() == UNSEEN;
    let words = if unread { UNREAD } else { value.as_str() };
    let why = note(state, live).filter(|_| unread || tone == Tone::Warn);
    with_why(format!("{label}: {words}"), why)
}

/// What the page shows for a value not asked yet.
const UNSEEN: &str = "--";

/// Each line on the held log as `[SETTINGS] Network: ...`, where a screen
/// reader and a boot check read what the page shows.
pub fn say_all(lines: &[String]) {
    for l in lines {
        let _ = log(&Line::new(b"SETTINGS").text(b"Network: ").text(l.as_bytes()));
    }
}

/// After a key on the Network page: the control now under the cursor, and
/// for a key that changes a value, what came of it.
pub fn say_key(state: &State, changed: bool) {
    let mut lines: Vec<String> = focused_line(state).into_iter().collect();
    if changed {
        lines.extend(status_line(state));
    }
    say_all(&lines);
}
