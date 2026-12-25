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

//! The focus proof: focus shows. For every widget that takes focus, in every
//! theme and live state and on every ground, the pixels focus changes change
//! by 3:1 or more, as WCAG 2.2 asks of a focus indicator (2.4.13), over at
//! least three quarters of a line one hair wide all the way round. A ring is
//! two hairs wide, so the pixels focus changes run half their number in
//! length, and three eighths of them must clear 3:1: the antialiased edges
//! of the ring change by less and are not counted.

use nonos_toolkit::icons::IconId;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{
    Button, Checkbox, Field, IconButton, NavItem, Pill, Radio, Row, Slider, State, Switch, Tabs,
};

use super::boxes::boxes;
use super::button::KINDS;
use super::canvas::Canvas;
use super::pill::TONES;
use super::serial::{per_theme, serial};
use super::widget::Widget;
use crate::wcag::ratio;

/// The states focus is drawn over: every live mix of hovered, pressed and
/// selected.
fn live() -> impl Iterator<Item = State> {
    (0u8..8).map(|b| State {
        hovered: b & 1 != 0,
        pressed: b & 2 != 0,
        selected: b & 4 != 0,
        focused: false,
        disabled: false,
    })
}

/// A line for each way `w` shows focus too faintly in the theme in force.
fn faint<W: Widget>(theme: &str, name: &str, w: W) -> Vec<String> {
    let r = roles();
    let grounds = [("bg", r.bg), ("surface", r.surface), ("raised", r.raised)];
    let at = boxes(w.pref())[0];
    let mut out = Vec::new();
    for (ground, fill) in grounds.map(|(n, c)| (n, c.argb())) {
        for st in live() {
            let draw = |s: State| Canvas::new(at, fill).painted(|fb| w.with(s).paint(fb, at));
            let (off, on) = (draw(st), draw(State { focused: true, ..st }));
            let moved = on.diff(&off);
            let strong = moved.iter().filter(|&&(x, y)| ratio(on.get(x, y), off.get(x, y)) >= 3.0);
            let strong = strong.count() as u32;
            let need = moved.len() as u32 * 3 / 8;
            if moved.is_empty() || strong < need {
                out.push(format!("{theme}: {name} {st:?} on {ground}: {strong} of {need} at 3:1"));
            }
        }
    }
    out
}

fn check<W: Widget>(fails: &mut Vec<String>, theme: &str, all: &[(String, W)]) {
    for (name, w) in all {
        fails.extend(faint(theme, name, *w));
    }
}

#[test]
fn focus_changes_what_it_marks_by_three_to_one_in_every_theme() {
    let _g = serial();
    let named = |n: &str| n.to_string();
    let mut fails = Vec::new();
    per_theme(|theme| {
        let buttons = KINDS.map(|(n, k)| (named(n), Button::new("Save").kind(k)));
        check(&mut fails, theme, &buttons);
        check(&mut fails, theme, &TONES.map(|(n, t)| (named(n), Pill::new("Online").tone(t))));
        let nav = NavItem::new("Network").icon(IconId::SettingsNetwork);
        check(&mut fails, theme, &[(named("nav"), nav), (named("nav active"), nav.active(true))]);
        check(&mut fails, theme, &[(named("row"), Row::new("Wi-Fi").value("Home").chevron())]);
        check(
            &mut fails,
            theme,
            &[(named("on"), Switch::new(true)), (named("off"), Switch::new(false))],
        );
        check(
            &mut fails,
            theme,
            &[(named("half"), Slider::new(5, 10)), (named("full"), Slider::new(10, 10))],
        );
        let boxes = [
            (named("checked"), Checkbox::new(true).label("Wi-Fi")),
            (named("clear"), Checkbox::new(false).label("Wi-Fi")),
        ];
        check(&mut fails, theme, &boxes);
        check(
            &mut fails,
            theme,
            &[
                (named("picked"), Radio::new(true).label("Dark")),
                (named("unpicked"), Radio::new(false).label("Dark")),
            ],
        );
        let field = Field::new("Grüße").caret(Some(2));
        check(
            &mut fails,
            theme,
            &[(named("field"), field), (named("empty"), Field::new("").placeholder("Name"))],
        );
        check(&mut fails, theme, &[(named("icon button"), IconButton::new(IconId::Files))]);
        check(&mut fails, theme, &[(named("tabs"), Tabs::new(&["One", "Two", "Three"], 1))]);
    });
    assert!(fails.is_empty(), "{} cases\n{}", fails.len(), fails.join("\n"));
}
