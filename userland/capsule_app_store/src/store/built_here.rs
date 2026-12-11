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

//! What the card of an app built on this machine says of its build, from
//! the proof anchors its release carries: the recipe digest (anchor 0) and
//! BLAKE3-256 of the start tag (anchor 1), each in groups of four as the
//! developer key is. Only for a `community.` listing whose release this
//! machine vouched for.

use alloc::string::String;
use alloc::vec::Vec;

use super::developer_key::{grouped, hex};
use super::source::Source;

pub const HEADING: &str = "Built on this machine";
pub const SENTENCE: &str = "The kernel checks this start tag every time the app starts.";

/// The label of each row, by the anchor it shows.
pub const ROWS: [&str; 2] = ["Recipe", "Start tag"];
const START_TAG: usize = 1;

/// The block: its rows, label then grouped digest, and whether it names
/// the start tag. None for any other listing, or when no anchor is set.
pub fn shown(
    listing_id: &[u8],
    vouched: bool,
    anchors: &[[u8; 32]],
) -> Option<(Vec<(&'static str, String)>, bool)> {
    if Source::of(listing_id) != Source::Community || !vouched {
        return None;
    }
    let mut rows = Vec::new();
    let mut tag = false;
    for (at, label) in ROWS.iter().enumerate() {
        let Some(a) = anchors.get(at).filter(|a| **a != [0; 32]) else { continue };
        rows.push((*label, grouped(&hex(a))));
        tag |= at == START_TAG;
    }
    (!rows.is_empty()).then_some((rows, tag))
}
