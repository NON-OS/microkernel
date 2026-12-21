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
//! The ink of the duration beside a command block.
//! What a press on the view controls and the activity bar does.

use nonos_app_skeleton::EventOutcome;

use super::super::app::Editor;
use super::super::screen::Screen;

impl Editor {
    // Apply a view-control click: 0 zoom out, 1 zoom in, 2 cycle the theme. The
    // theme is process-wide, so it is not tied to the active document.
    pub(super) fn toolbar_action(&mut self, btn: usize) {
        use super::super::layout::{MAX_SCALE, MIN_SCALE};
        match btn {
            0 => {
                let doc = self.doc();
                doc.font_scale = doc.font_scale.saturating_sub(1).max(MIN_SCALE);
            }
            1 => {
                let doc = self.doc();
                doc.font_scale = (doc.font_scale + 1).min(MAX_SCALE);
            }
            _ => super::super::theme::cycle(),
        }
    }

    pub(in crate::editor) fn activity_press(&mut self, target: Screen) -> EventOutcome {
        if self.screen == target {
            if target == Screen::Editor {
                self.sidebar_open = !self.sidebar_open;
                if self.sidebar_open {
                    self.tree.reload(self.owner_pid);
                }
            }
        } else {
            self.screen = target;
        }
        EventOutcome::Repaint
    }
}
