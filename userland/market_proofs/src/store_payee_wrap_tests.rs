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

//! The detail pane sets a paid listing's payee line with the toolkit's
//! `text::wrap_hard`: the address, wider than the pane, is cut inside itself,
//! so every byte of the line is on some line and no line runs past the pane.

use nonos_toolkit::widgets::text::{width, wrap_hard};

use crate::store::payee::CHECKED;
use crate::store::ui::metrics::metrics;

/// EIP-55's own examples, as `address_text` spells them.
const PAYEES: [&str; 2] =
    ["0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed", "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"];

#[test]
fn the_payee_line_is_whole_and_inside_the_pane() {
    let m = metrics();
    let pane = m.detail_w - m.detail_pad * 2;
    for payee in PAYEES {
        let line = [&b"pays: "[..], payee.as_bytes(), CHECKED].concat();
        let line = core::str::from_utf8(&line).unwrap();
        for room in (120..=pane).step_by(7).chain([pane]) {
            let lines = wrap_hard(line, room, m.small_px);
            let shown: String = lines.iter().map(|&(s, e)| &line[s..e]).collect();
            assert_eq!(shown.replace(' ', ""), line.replace(' ', ""), "{payee} at {room}");
            for &(s, e) in &lines {
                assert!(width(&line[s..e], m.small_px) <= room, "{} at {room}", &line[s..e]);
            }
        }
    }
}
