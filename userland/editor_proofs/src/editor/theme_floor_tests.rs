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
//! Every theme the editor offers, System and the four named ones, keeps the
//! text of the code pane at 4.5:1 or more on each ground it is drawn on, and
//! System does in every scheme the desktop offers.

use nonos_toolkit::theme::contrast::{at_least, BODY};
use nonos_toolkit::theme::store::{replace, snapshot};
use nonos_toolkit::theme::{Theme, SCHEMES};

use crate::editor::square_tests::lock;
use crate::theme::{active, cycle, name};

#[test]
fn code_pane_text_clears_the_body_floor_in_every_theme() {
    let _g = lock();
    while name() != "System" {
        cycle();
    }
    let mut short = Vec::new();
    for _ in 0..5 {
        check(&mut short, name());
        cycle();
    }
    let kept = snapshot();
    for (i, s) in SCHEMES.iter().enumerate() {
        replace(Theme::from_roles(s.bg, s.surface, s.accent, s.text, s.border));
        check(&mut short, &format!("System in scheme {i}"));
    }
    replace(kept);
    assert!(short.is_empty(), "under 4.5:1: {short:#?}");
}

/* What of the active theme falls under the floor, named `theme`. */
fn check(short: &mut Vec<String>, theme: &str) {
    {
        let t = active();
        let code = [t.background, t.current_line];
        let checks = [
            ("foreground", t.foreground, &code[..]),
            ("keyword", t.syn_keyword, &code[..]),
            ("string", t.syn_string, &code[..]),
            ("comment", t.syn_comment, &code[..]),
            ("number", t.syn_number, &code[..]),
            ("type", t.syn_type, &code[..]),
            ("function", t.syn_function, &code[..]),
            ("muted", t.muted, &code[..1]),
            ("line number", t.gutter_fg, &[t.gutter_bg][..]),
            ("selected text", t.foreground, &[t.selection][..]),
        ];
        for (role, ink, grounds) in checks {
            for &g in grounds {
                if !at_least(ink, g, BODY) {
                    short.push(format!("{theme} {role} {ink:#010X} on {g:#010X}"));
                }
            }
        }
    }
}
