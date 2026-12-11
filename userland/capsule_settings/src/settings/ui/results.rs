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

//! Search walks every section rather than the open one, so a query answers
//! "where does NONOS keep this?" instead of filtering what is already on screen.
//! Every row the cursor stops on is found by what it says: the label of a field,
//! a display or access knob, an action, a wallpaper, the network of an app.
//! The tables are small enough that recomputing per frame beats caching a list.

use nonos_policy_proto::apps::OPTIONAL;
use nonos_policy_proto::label_of;
use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;

use crate::settings::schema::blocks_for;
use crate::settings::schema::rows::Row;
use crate::settings::section::{Section, SECTIONS};

/// What the cursor stop of `row` numbered `i` within it says.
fn label(row: &Row, i: usize) -> Option<&'static [u8]> {
    match row {
        Row::Field(f) => Some(label_of(*f)),
        Row::Access(k) => Some(k.label().as_bytes()),
        Row::Action(l, _) => Some(l.as_bytes()),
        Row::Wallpapers => WALLPAPER_LABELS.get(i).copied(),
        Row::AppRoutes => OPTIONAL.get(i).map(|a| a.name),
        _ => None,
    }
}

/// Each cursor stop of `section`, in cursor order, with what it says.
fn stops(section: Section, mut each: impl FnMut(usize, &'static [u8]) -> bool) {
    let mut index = 0;
    for b in blocks_for(section) {
        for r in b.rows {
            for i in 0..crate::settings::schema::stops::stops(r) {
                if let Some(l) = label(r, i) {
                    if each(index, l) {
                        return;
                    }
                }
                index += 1;
            }
        }
    }
}

pub fn count(query: &str) -> usize {
    let mut n = 0;
    for section in SECTIONS {
        stops(section, |_, l| {
            n += usize::from(matches(l, query));
            false
        });
    }
    n
}

/// The match numbered `want`: its section, its cursor index there, and
/// what it says.
pub fn at(query: &str, want: usize) -> Option<(Section, usize, &'static [u8])> {
    let (mut n, mut found) = (0, None);
    for section in SECTIONS {
        stops(section, |index, l| {
            if matches(l, query) {
                if n == want {
                    found = Some((section, index, l));
                    return true;
                }
                n += 1;
            }
            false
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

fn matches(label: &[u8], query: &str) -> bool {
    let q = query.as_bytes();
    if q.is_empty() || q.len() > label.len() {
        return false;
    }
    label.windows(q.len()).any(|w| eq_fold(w, q))
}

fn eq_fold(a: &[u8], b: &[u8]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y))
}
