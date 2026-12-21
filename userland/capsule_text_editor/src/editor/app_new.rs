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
//! A new editor shell with one empty document, and the two lookups every
//! path through it makes: the document in front and whether its ribbon
//! shows (app).

use alloc::vec;
use alloc::vec::Vec;

use nonos_toolkit::widgets::{Controls, Pointer};

use super::super::screen::Screen;
use super::super::state::State;
use super::super::tree::FileTree;

use super::Editor;

impl Editor {
    pub fn new() -> Self {
        Editor {
            docs: vec![State::new()],
            active: 0,
            tree: FileTree::new(),
            mru: Vec::new(),
            sidebar_open: true,
            chord_ctrl_k: false,
            close_armed: None,
            quit_armed: false,
            owner_pid: 0,
            last_w: 0,
            last_h: 0,
            menu: None,
            mb_open: None,
            mb_layout: Vec::new(),
            rb_open: None,
            rb_layout: Vec::new(),
            menu_ptr: Pointer::new(),
            rb_ptr: Pointer::new(),
            st_ptr: Pointer::new(),
            act_ctl: Controls::acting_on_press(),
            ex_ctl: Controls::acting_on_press(),
            set_ctl: Controls::acting_on_press(),
            home_ctl: Controls::acting_on_press(),
            panel_ctl: Controls::acting_on_press(),
            entry: None,
            panel: None,
            kb_row: None,
            screen: Screen::Editor,
        }
    }

    /// Whether the formatting ribbon is on screen for the active document.
    ///
    /// One answer, used by the painter, the pane geometry and the hit test, so
    /// a click can never land on a band that is not drawn.
    pub(in crate::editor) fn ribbon_shown(&self) -> bool {
        self.docs
            .get(self.active)
            .map(|d| d.mode == super::super::mode::Mode::Document)
            .unwrap_or(false)
    }

    pub(in crate::editor) fn doc(&mut self) -> &mut State {
        let i = self.active.min(self.docs.len().saturating_sub(1));
        &mut self.docs[i]
    }
}
