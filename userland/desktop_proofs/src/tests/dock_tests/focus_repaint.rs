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

//! What a focus change repaints: the strips, then whatever else is owed,
//! each shown with the bar named and committed only once shown.

#[test]
fn a_focus_repaint_shows_the_strips_and_commits_only_what_is_owed() {
    const REPAINT: &str = include_str!("../../../../capsule_desktop_shell/src/server/repaint.rs");
    const FOCUS: &str =
        include_str!("../../../../capsule_desktop_shell/src/server/repaint_focus.rs");
    let focus = FOCUS.split("pub fn repaint_focus").nth(1).expect("repaint_focus");
    let body = focus.split("\n}\n").next().expect("its body");
    assert!(!body.contains("ctx.width, ctx.height);\n    ctx.taskbar"), "no whole commit");
    assert!(body.contains("show_parts(ctx, parts);"), "the strips, then what else is owed");
    assert!(body.contains("return repaint(ctx);"), "owed whole, shown whole");
    let show = REPAINT.split("pub(super) fn show_parts").nth(1).expect("show_parts");
    let show = show.split("\n}\n").next().expect("its body");
    assert!(show.contains("Changed::Part(x, y, w, h)"), "presented with the bar named");
    assert!(show.contains("painted.owed().of(parts.as_slice())"), "committed only what is owed");
}
