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

//! The search screen's hits (screen_search.rs paints them): the query run
//! against the store, the reserved sidecars left out; the filetype chips
//! counted over every hit; and the hits split into name and content lines
//! at the rhythm the screen draws and the hit test walks.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{search, SEARCH_CONTENT, SEARCH_NAMES};

use super::super::entries::RESERVED_PREFIX;
use super::super::file_kind::kind_of_name;
use super::super::filetype::Kind;
use super::super::layout::metrics;
use super::super::recents_chips::{chips_bottom, kind_chips, KindChip};
use super::super::recents_filter::keeps_kind;
use super::super::recents_tally::kind_tally;
use super::super::screen_list::Line;
use super::super::screen_row::{label_adv, list_row_h};
use super::super::state::State;

const MAX_HITS: u32 = 256;

/// Runs the query against the store and keeps the hits the manager is willing
/// to show; the reserved sidecar namespace is filtered here so no caller has to
/// remember to. A fresh hit set retires the old chip, whose count no longer
/// describes anything.
pub fn run_search(state: &mut State) {
    state.hits.clear();
    state.hit_filter = None;
    if state.query.is_empty() {
        return;
    }
    let flags = SEARCH_NAMES | SEARCH_CONTENT;
    if let Ok(hits) = search(state.owner_pid, state.query.as_bytes(), flags, MAX_HITS) {
        state.hits =
            hits.into_iter().filter(|(_, _, path)| !path.starts_with(RESERVED_PREFIX)).collect();
    }
}

/// The filetype chip row for the hit set, counted over the *unfiltered* hits so
/// every count is a real number of results and the axis never collapses.
pub fn search_chip_row(state: &State) -> Vec<KindChip> {
    kind_chips(&kind_tally(state.hits.iter().map(hit_kind)), state.win_w)
}

// The store reports kind 2 for a directory hit whether or not the path carries a
// trailing separator, so the chip axis reads that rather than guessing from the
// name -- otherwise a folder would be counted under its extension.
fn hit_kind(hit: &(u32, u32, String)) -> Kind {
    match hit.0 == 2 || hit.2.ends_with('/') {
        true => Kind::Dir,
        false => kind_of_name(hit.2.as_str()),
    }
}

/// One split of `state.hits` into the screen's line list: name hits (kinds 0
/// and 2) above, content hits (kind 1) below with their 1-based line number in
/// the meta column. The chip row fixes the first y and the headings occupy their
/// own slots, so `screen_hit` walks the exact rhythm drawn here.
pub fn search_lines(state: &State) -> Vec<Line> {
    let m = metrics();
    let bottom = state.win_h.saturating_sub(m.footer_h);
    let mut out = Vec::new();
    let mut y = chips_bottom(&search_chip_row(state));
    for (label, content) in [("TOP RESULTS", false), ("OTHER RESULTS", true)] {
        let mut headed = false;
        for (kind, line, path) in state.hits.iter().filter(|h| section_of(h, content, state)) {
            if y + list_row_h() > bottom {
                break;
            }
            if !headed {
                out.push(Line::head(y, label_adv(), label));
                y += label_adv();
                headed = true;
            }
            let meta = if content { alloc::format!("line {line}") } else { String::new() };
            let dir = *kind == 2 || path.ends_with('/');
            out.push(Line::row(y, list_row_h(), path, meta, dir));
            y += list_row_h();
        }
        if headed {
            y += m.section_gap;
        }
    }
    out
}

// A hit belongs to the content section when the store matched inside the file,
// and survives at all only if the active filetype chip keeps it.
fn section_of(hit: &(u32, u32, String), content: bool, state: &State) -> bool {
    (hit.0 == 1) == content && keeps_kind(state.hit_filter, hit_kind(hit))
}
