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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Pointer;

use super::rail_left;
use super::rail_scroll::{column, RailFit};
use crate::layout::Layout;
use crate::palette::{Index, Palette};
use crate::rail::Rail;
use crate::term::prefs::types::Project;
use crate::term::state::State;
use crate::term::theme::types::Theme;

#[path = "complete_panel.rs"]
mod complete_panel;
#[path = "compose_tab.rs"]
mod compose_tab;
#[path = "theme_panel.rs"]
mod theme_panel;
use compose_tab::paint;

/// The splash's swatches: red through white, then bright black.
const SWATCHES: core::ops::Range<usize> = 1..9;

/// What a frame paints around the active tab: every tab, which one is active,
/// the rail and its pinned paths, the pointer over it, and whether the palette
/// is up.
pub struct Scene<'a> {
    pub tabs: &'a [State],
    pub active: usize,
    pub rail: &'a Rail,
    pub projects: &'a [Project],
    pub monitor: bool,
    pub scroll: u32,
    pub ptr: &'a Pointer,
    pub pal: &'a Palette,
    pub rail_open: bool,
}

pub fn paint_tabs(scene: &Scene, fb: &mut PaintBuffer, t: &Theme, font_scale: u32) -> Layout {
    let Scene { tabs, active, projects, pal, rail_open, monitor, .. } = *scene;
    let l = paint(&tabs[active], fb, t, font_scale, rail_open);
    if l.left_rail.w > 0 {
        let fit = RailFit {
            sessions: tabs.len() as u32,
            projects: projects.len() as u32,
            telemetry: monitor,
        };
        let c = column(l.left_rail, scene.scroll, fit);
        rail_left::draw(fb, &c, scene.ptr, (tabs, active), projects, scene.rail, monitor);
    }
    if pal.open {
        let ix = Index::build(tabs, active, projects);
        super::palette::draw(fb, l.body, pal, ix.slice());
    }
    l
}
