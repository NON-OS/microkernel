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

//! The window as it opens on a 1080p, 1440p and 2160p canvas shows every
//! list column beside the info panel. Its own binary, so setting the scale
//! races no other test.

use files_screen_proofs::fm::layout::{content_w, content_x};
use files_screen_proofs::fm::list_cols::cols;
use files_screen_proofs::fm::manifest::manifest;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;

#[test]
fn the_window_opens_wide_enough_for_every_list_column() {
    for (dw, dh) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
        learn_display(dw, dh);
        // As fit_display sizes it: the logical manifest scaled, then fitted.
        let (mut m, s) = (manifest(), scale());
        (m.width, m.height) = (s.px(m.width), s.px(m.height));
        let at = fit_manifest(m, dw, dh, 0);
        let w = content_rect_at(at.width, at.height, false, quarters_for(dw, dh)).w;
        let c = cols(content_x(), content_w(w));
        let hidden: Vec<&str> = c.cols.iter().filter(|c| !c.shown()).map(|c| c.label).collect();
        assert!(hidden.is_empty(), "{dw}x{dh}: a {w} pixel window hides {hidden:?}");
    }
}
