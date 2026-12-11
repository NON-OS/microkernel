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

//! Contrast everywhere the roles of the toolkit put text (O-T6), in every colour
//! scheme the person can choose: every body ink (text, text_2, muted,
//! accent_text) at least 4.5:1 on every ground a window paints (bg,
//! surface, raised, sunken, inset), the text on an accent fill 4.5:1 on it,
//! and quiet, derived for large text and marks that are not text, at least
//! 3:1. disabled is the one role held to neither: WCAG 2.1 1.4.3 exempts
//! the text of an inactive control.

use nonos_toolkit::theme::contrast::{at_least, BODY, LARGE};
use nonos_toolkit::theme::{from_theme, Theme, SCHEMES};

#[test]
fn every_ink_meets_its_floor_on_every_ground_in_every_scheme() {
    let mut short = Vec::new();
    for (i, s) in SCHEMES.iter().enumerate() {
        let t = Theme::from_roles(s.bg & 0x00FF_FFFF, s.surface, s.accent, s.text, s.border);
        let r = from_theme(&t);
        let grounds = [
            ("bg", r.bg.argb()),
            ("surface", r.surface.argb()),
            ("raised", r.raised.argb()),
            ("sunken", r.sunken.argb()),
            ("inset", r.inset.argb()),
        ];
        let inks = [
            ("text", r.text.argb(), BODY),
            ("text_2", r.text_2.argb(), BODY),
            ("muted", r.muted.argb(), BODY),
            ("accent_text", r.accent_text.argb(), BODY),
            ("quiet", r.quiet.argb(), LARGE),
        ];
        for (g, ground) in grounds {
            for (n, ink, floor) in inks {
                if !at_least(ink, ground, floor) {
                    short.push(format!("scheme {i}: {n} on {g} under {}:1", floor as f32 / 10.0));
                }
            }
        }
        if !at_least(r.on_accent.argb(), r.accent.argb(), BODY) {
            short.push(format!("scheme {i}: on_accent on accent under 4.5:1"));
        }
    }
    assert!(short.is_empty(), "{short:#?}");
}
