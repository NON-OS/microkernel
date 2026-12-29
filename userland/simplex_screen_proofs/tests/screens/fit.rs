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

//! The window's text fitted to a width, measured as the window measures it.

use nonos_app_skeleton::measure_ttf;
use simplex_screen_proofs::model::says::KEYS;
use simplex_screen_proofs::ui::fit::{ellipsize, pack, wrap};
use simplex_screen_proofs::ui::metrics::{LIST_W, PAD, SMALL_PX};

#[test]
fn a_line_too_wide_is_cut_or_wrapped_within_its_width() {
    let text = "the train was late again so I will be there a little after seven";
    let cut = ellipsize(text, 14.0, 120);
    assert!(cut.ends_with("...") && cut.len() < text.len(), "{cut}");
    let lines = wrap(text, 14.0, 120);
    assert!(lines.len() > 1, "{lines:?}");
    assert_eq!(lines.join(" "), text, "nothing is lost");
}

#[test]
fn the_keys_at_the_foot_of_the_list_are_whole_on_every_width() {
    for max in (60..=LIST_W * 2).step_by(7) {
        let lines = pack(&KEYS, "  ", SMALL_PX, max);
        for line in &lines {
            assert!(measure_ttf(line, SMALL_PX).max(0) as u32 <= max, "{max}: {line}");
        }
        let fit = |k: &&str| measure_ttf(k, SMALL_PX).max(0) as u32 <= max;
        if KEYS.iter().all(fit) {
            assert_eq!(
                lines.join("  "),
                KEYS.join("  "),
                "{max}: each key with its word, in order"
            );
        }
    }
    let at_list = pack(&KEYS, "  ", SMALL_PX, LIST_W - 2 * PAD);
    assert!(at_list.len() > 1 && at_list.iter().all(|l| !l.contains("...")), "{at_list:?}");
}
