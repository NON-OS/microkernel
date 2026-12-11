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

use capsule_browser_proofs::browser::ui::sidebar_geom::{groups_head, rows, RowKind};
use nonos_toolkit::widgets::{Controls, Step};

use super::kit::{at_scale, changed, look, mid, paint, side};
use super::press_tests::scales;

#[test]
fn only_the_row_on_show_is_marked() {
    for (q, rail) in scales() {
        let _g = at_scale(q);
        let (s, mut c) = (side(rail, 1400), Controls::acting_on_press());
        let one = paint(rail, s, &look(Some(RowKind::Tabs), false), &mut c);
        let two = paint(rail, s, &look(Some(RowKind::History), false), &mut c);
        let ours = |k| k == Some(RowKind::Tabs) || k == Some(RowKind::History);
        let diff = changed(&one, &two, s);
        assert!(!diff.is_empty() && diff.iter().all(|&(x, y)| ours(c.at(x, y))), "{rail} {q}");
    }
}

#[test]
fn a_full_window_s_new_group_takes_nothing() {
    for q in [4, 5, 6, 8] {
        let _g = at_scale(q);
        let (s, k, mut c) = (side(false, 1400), look(None, true), Controls::acting_on_press());
        let unlit = paint(false, s, &k, &mut c);
        let row = rows(false, s, 2).into_iter().find(|r| r.kind == RowKind::NewGroup).unwrap();
        let (x, y) = mid(row.rect);
        c.moved(x, y);
        assert_eq!(paint(false, s, &k, &mut c), unlit, "lit at {q}");
        assert!(!matches!(c.pressed(x, y), Step::Act(_)) && c.at(x, y).is_none(), "at {q}");
    }
}

#[test]
fn the_group_section_starts_with_its_first_group_or_the_create_action() {
    for (q, height) in [(4, 1080), (8, 2160)] {
        let _g = at_scale(q);
        let s = side(false, height);
        let mut controls = Controls::acting_on_press();
        let mut k = look(Some(RowKind::Tabs), false);
        for (groups, first) in [(&[][..], RowKind::NewGroup), (k.groups, RowKind::Group(0))] {
            k.groups = groups;
            let head = groups_head(false, s, groups.len()).unwrap();
            let row = rows(false, s, groups.len()).into_iter().find(|r| r.kind == first).unwrap();
            assert_eq!(row.rect.y, head.bottom(), "first group action at scale {q}");
            let pixels = paint(false, s, &k, &mut controls);
            let (x, y) = mid(row.rect);
            assert_eq!(controls.at(x, y), Some(first));
            let contains_ink = (row.rect.y..row.rect.bottom()).any(|y| {
                (row.rect.x..row.rect.right()).any(|x| pixels[(y * s.right() + x) as usize] != 0)
            });
            assert!(contains_ink, "row has no paint at scale {q}");
        }
    }
}
