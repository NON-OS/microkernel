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

//! Every part frame takes the toasts with it, and the dock is counted drawn
//! only once a frame showed it: pinned in the shell's source.

const REPAINT: &str = include_str!("../../../../capsule_desktop_shell/src/server/repaint.rs");
const FOCUS: &str = include_str!("../../../../capsule_desktop_shell/src/server/repaint_focus.rs");
const TASKBAR: &str =
    include_str!("../../../../capsule_desktop_shell/src/server/refresh_taskbar.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).expect("the function");
    let end = src[at..].find("\n}\n").expect("its end");
    &src[at..at + end]
}

#[test]
fn every_part_frame_takes_the_toasts_and_commits_only_once_shown() {
    let owed = body(REPAINT, "pub(super) fn owed_parts(");
    assert!(owed.contains("ctx.toast_view.toasts_drawn != ctx.toasts.generation()"));
    assert!(owed.contains("toast_rect(ctx.main().0, ctx.main().1)"));
    assert!(owed.contains("ctx.lock.screen.covers()"));
    let show = body(REPAINT, "pub(super) fn show_parts(");
    // Drawn as the band of rows the parts change (render/band_frame.rs).
    let painted = "paint_chrome_parts(ctx, Changed::Part(x, y, w, h), parts.as_slice());";
    assert!(show.contains(painted));
    assert!(show.contains("for &(x, y, w, h) in painted.owed().of(parts.as_slice()) {"));
    let part = body(REPAINT, "pub fn repaint_part(");
    assert!(part.contains("owed_parts(ctx, &[area(r)], dock_owed(ctx))"));
    let focus = body(FOCUS, "pub fn repaint_focus(");
    assert!(focus.contains("owed_parts(ctx, &strips, false)"), "the strips hold the dock");
    let dock = body(TASKBAR, "pub fn refresh_taskbar(");
    assert!(dock.contains("owed_parts(ctx, &[(r.x, r.y, r.w, r.h)], false)"));
    assert!(dock.contains("ctx.taskbar.drawn = ctx.taskbar.visible;"));
}
