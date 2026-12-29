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

//! The app runtime's bar, dock, work area and full screen at the shell's
//! scale, the same numbers the shell draws with.

use super::latch::SCALE_LATCH;
use crate::shell_scale::quarters_for;
use crate::ui_font::{px, set_scale};

pub(super) const SCREENS: [(u32, u32); 4] = [(1280, 800), (1920, 1080), (2560, 1600), (3840, 2160)];

#[test]
fn the_runtimes_chrome_is_the_shells_at_every_scale() {
    let _held = SCALE_LATCH.lock().unwrap_or_else(|e| e.into_inner());
    // The app runtime keeps windows below the bar the shell draws, so its
    // number is the shell's own at every scale.
    use crate::runner::chrome::menubar_for;
    for (w, h) in SCREENS {
        set_scale(quarters_for(w, h));
        assert_eq!(nonos_toolkit::design::scale::scale().px(46), px(46), "{w}x{h}");
        crate::shell_label_tests::label_reads_as_shell_text(&format!("{w}x{h}"));
        crate::shell_menu_tests::menus_light_where_they_are_clicked(&format!("{w}x{h}"));
        crate::shell_prompt_tests::prompts_light_where_they_are_clicked(&format!("{w}x{h}"));
        crate::shell_pkg_prompt::tests::pkg_prompt_shows_the_whole_list(&format!("{w}x{h}"), w, h);
        crate::shell_pkg_prompt::tests::pkg_prompt_holds_approve_while_cut(
            &format!("{w}x{h}"),
            w,
            h,
        );
        crate::shell_pkg_prompt::tests::named_prompts_hold_while_cut(&format!("{w}x{h}"), w, h);
        crate::shell_toast_tests::toasts_stack_in_their_boxes(&format!("{w}x{h}"));
        #[cfg(feature = "desktop-dock")]
        crate::shell_dock_tests::dock_tiles_light_where_they_are_clicked(&format!("{w}x{h}"));
        crate::shell_cut_tests::cuts_agree_with_the_old_cut(&format!("{w}x{h}"));
        crate::shell_page_tabs_tests::page_tabs_select_where_they_are_clicked(&format!("{w}x{h}"));
        assert_eq!(menubar_for(w, h), px(46), "{w}x{h}");
        // Green takes full screen: from the foot of the bar down to the
        // bottom edge, the full width, dock or none.
        let (x, y, ww, wh) = crate::runner::chrome::full_screen(w, h);
        assert_eq!((x, y, ww), (0, px(46), w), "{w}x{h}");
        assert_eq!(y + wh, h, "{w}x{h}: down to the bottom edge");
    }
    set_scale(4);
}

/* With no band kept at the foot (no dock), the work area a new window is
 * sized and placed in runs from the foot of the bar to the bottom edge, and
 * the shell keeps nothing there: its toasts and menus stop at the edge. */
#[test]
fn with_no_band_the_work_area_runs_to_the_bottom_edge() {
    let _held = SCALE_LATCH.lock().unwrap_or_else(|e| e.into_inner());
    use crate::runner::chrome::{band_for, work_area};
    for (w, h) in SCREENS {
        set_scale(quarters_for(w, h));
        assert_eq!(band_for(0, w, h), 0, "{w}x{h}");
        let (x, y, ww, wh) = work_area(w, h, 0);
        assert_eq!((x, y, ww), (0, px(46), w), "{w}x{h}");
        assert_eq!(y + wh, h, "{w}x{h}: the work area reaches the bottom edge");
        #[cfg(not(feature = "desktop-dock"))]
        assert_eq!(crate::render::layout::foot_top(w, h), h, "{w}x{h}: nothing kept at the foot");
    }
    set_scale(4);
}
