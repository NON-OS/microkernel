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

//! The card of an app built on this machine names its developer key as the
//! trust prompt does: BLAKE3-256 of the key in 64 lowercase hex digits, in
//! groups of four, every digit inside the detail pane. Other listings show
//! no key row.

use nonos_toolkit::widgets::text::{width, wrap_hard};

use nonos_market_proto::key_id::hex;

use crate::store::developer_key::{shown, LABEL};
use crate::store::ui::metrics::metrics;

/// The key 0x00, 0x01, ... 0x1f and its id, worked out once and pinned.
const KEY_ID: &str = "e528e95798037df410543d9f31e396ecdd458d71b157d6014398bae32fb56c65";

fn key() -> [u8; 32] {
    core::array::from_fn(|i| i as u8)
}

#[test]
fn the_id_is_blake3_of_the_key_in_lowercase_hex() {
    let id = hex(blake3::hash(&key()).as_bytes());
    assert_eq!(&id[..], blake3::hash(&key()).to_hex().as_bytes());
    assert_eq!(&id[..], KEY_ID.as_bytes());
}

#[test]
fn a_community_card_says_the_id_in_groups_of_four() {
    let said = shown(b"community.hello", &key()).unwrap();
    let groups: Vec<&str> = said.split(' ').collect();
    assert_eq!(groups.len(), 16);
    assert!(groups.iter().all(|g| g.len() == 4));
    assert_eq!(groups.concat(), KEY_ID);
}

#[test]
fn every_digit_is_drawn_inside_the_pane() {
    let m = metrics();
    let pane = m.detail_w - m.detail_pad * 2;
    assert!(width(LABEL, m.small_px) <= pane);
    let said = shown(b"community.hello", &key()).unwrap();
    assert!(wrap_hard(&said, pane, m.small_px).len() <= 3, "a short block at the pane");
    for room in (120..=pane).step_by(7).chain([pane]) {
        let lines = wrap_hard(&said, room, m.small_px);
        let drawn: String = lines.iter().map(|&(s, e)| &said[s..e]).collect();
        assert_eq!(drawn.replace(' ', ""), KEY_ID, "at {room}");
        for &(s, e) in &lines {
            assert!(width(&said[s..e], m.small_px) <= room, "{} at {room}", &said[s..e]);
        }
    }
}

#[test]
fn other_listings_show_no_key_row() {
    for id in [&b"linux.htop"[..], b"linux.qwen-small", b"nonos.files", b"communityx", b""] {
        assert!(shown(id, &key()).is_none(), "{}", String::from_utf8_lossy(id));
    }
}
