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

//! The card of an app built on this machine and vouched for here shows its
//! recipe digest and start tag digest from the proof anchors, in groups of
//! four, every digit inside the detail pane, and says the kernel checks the
//! start tag. Other listings, an unvouched release, and absent or zero
//! anchors show no row.

use nonos_toolkit::widgets::text::{width, wrap, wrap_hard};

use crate::store::built_here::{shown, HEADING, ROWS, SENTENCE};
use crate::store::developer_key::hex;
use crate::store::ui::metrics::metrics;

const ID: &[u8] = b"community.hello";

fn anchors() -> Vec<[u8; 32]> {
    vec![core::array::from_fn(|i| i as u8), [0xAB; 32], [0x77; 32]]
}

#[test]
fn a_vouched_community_card_shows_recipe_and_start_tag() {
    let (rows, tag) = shown(ID, true, &anchors()).unwrap();
    assert!(tag, "the start tag is named");
    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), ROWS);
    for ((_, said), a) in rows.iter().zip(anchors()) {
        let groups: Vec<&str> = said.split(' ').collect();
        assert_eq!(groups.len(), 16);
        assert!(groups.iter().all(|g| g.len() == 4));
        assert_eq!(groups.concat().as_bytes(), hex(&a));
        assert_eq!(groups.concat(), blake3::Hash::from(a).to_hex().as_str());
    }
}

#[test]
fn an_absent_or_zero_anchor_has_no_row() {
    let only_recipe = &anchors()[..1];
    let (rows, tag) = shown(ID, true, only_recipe).unwrap();
    assert_eq!((rows.len(), rows[0].0, tag), (1, "Recipe", false));
    let zero_recipe = [[0; 32], [0xAB; 32]];
    let (rows, tag) = shown(ID, true, &zero_recipe).unwrap();
    assert_eq!((rows.len(), rows[0].0, tag), (1, "Start tag", true));
    assert!(shown(ID, true, &[]).is_none(), "no anchors, no block");
    assert!(shown(ID, true, &[[0; 32], [0; 32], [9; 32]]).is_none());
}

#[test]
fn other_or_unvouched_listings_show_no_block() {
    assert!(shown(ID, false, &anchors()).is_none(), "not vouched for here");
    for id in [&b"linux.htop"[..], b"nonos.files", b"communityx", b""] {
        assert!(shown(id, true, &anchors()).is_none(), "{}", String::from_utf8_lossy(id));
    }
}

#[test]
fn every_digit_and_word_is_drawn_inside_the_pane() {
    let m = metrics();
    let pane = m.detail_w - m.detail_pad * 2;
    for s in [HEADING].iter().chain(ROWS.iter()) {
        assert!(width(s, m.small_px) <= pane, "{s}");
    }
    let (rows, _) = shown(ID, true, &anchors()).unwrap();
    for (_, said) in &rows {
        assert!(wrap_hard(said, pane, m.small_px).len() <= 3, "a short block at the pane");
        for room in (120..=pane).step_by(7).chain([pane]) {
            let lines = wrap_hard(said, room, m.small_px);
            let drawn: String = lines.iter().map(|&(s, e)| &said[s..e]).collect();
            assert_eq!(drawn.replace(' ', ""), said.replace(' ', ""), "at {room}");
            assert!(lines.iter().all(|&(s, e)| width(&said[s..e], m.small_px) <= room));
        }
    }
    let lines = wrap(SENTENCE, pane, m.small_px);
    let drawn: Vec<&str> = lines.iter().map(|&(s, e)| SENTENCE[s..e].trim()).collect();
    assert_eq!(drawn.join(" "), SENTENCE, "every word of the sentence");
    assert!(lines.iter().all(|&(s, e)| width(&SENTENCE[s..e], m.small_px) <= pane));
    assert!(!SENTENCE.contains('\''), "no apostrophe");
}
