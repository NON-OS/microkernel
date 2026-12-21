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

//! Every ink the window draws text in clears the 4.5:1 body floor on every
//! ground it's drawn on, in every scheme the system offers.

use nonos_toolkit::theme::contrast::{at_least, BODY};
use nonos_toolkit::theme::store::replace;
use nonos_toolkit::theme::{Theme, SCHEMES};

use crate::theme::colors;

#[test]
fn every_text_ink_clears_the_body_floor_in_every_scheme() {
    for (i, s) in SCHEMES.iter().enumerate() {
        replace(Theme::from_roles(s.bg, s.surface, s.accent, s.text, s.border));
        let c = colors();
        let grounds = [c.ground, c.pane, c.sent, c.selected];
        let inks = [("text", c.text), ("muted", c.muted), ("fail", c.fail)];
        for (name, ink) in inks {
            for g in grounds {
                assert!(at_least(ink, g, BODY), "scheme {i}: {name} {ink:08X} on {g:08X}");
            }
        }
        for g in [c.pane, c.sent] {
            assert!(at_least(c.accent_text, g, BODY), "scheme {i}: a name on {g:08X}");
        }
        assert!(at_least(c.on_accent, c.accent, BODY), "scheme {i}: the badge");
    }
}
