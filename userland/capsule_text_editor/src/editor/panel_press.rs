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

//! An open panel takes the whole next press: a Special Character row inserts
//! its text at the caret, anything else just dismisses the panel. Its rows
//! are fed the pointer through the controls the painter laid them out in.
//!
//! It and the menu bar, which F10 opens, take every key while open too, so
//! none reaches the text behind them and each row is reached without a
//! pointer.

use nonos_app_skeleton::{feed, EventOutcome, InputEvent, InputKind};
use nonos_toolkit::widgets::Step;

use super::app::Editor;
use super::menubar::{menu_key, Keyed};
use super::panel::{panel_key, Panel, PanelKey};
use super::specials::SPECIALS;

impl Editor {
    pub(super) fn open_panel(&mut self, panel: Panel) {
        (self.panel, self.kb_row) = (Some(panel), None);
    }

    /// Feeds a pointer event to the open panel's rows. With none open the
    /// pointer has left them.
    pub(super) fn panel_step(&mut self, event: &InputEvent) -> Step<usize> {
        if self.panel.is_none() {
            return self.panel_ctl.left();
        }
        feed(&mut self.panel_ctl, event)
    }

    /// What an open panel makes of `step`: a press anywhere closes it, a
    /// picked row first inserting its text, and a row lighting repaints.
    pub(super) fn panel_event(
        &mut self,
        event: &InputEvent,
        step: Step<usize>,
    ) -> Option<EventOutcome> {
        self.panel?;
        if event.kind != InputKind::ButtonDown {
            return (step == Step::Repaint).then_some(EventOutcome::Repaint);
        }
        self.panel = None;
        if let Step::Act(i) = step {
            self.insert_special(i);
        }
        Some(EventOutcome::Repaint)
    }

    /// Special Character row `i`'s text at the caret.
    pub(super) fn insert_special(&mut self, i: usize) {
        let Some((_, text)) = SPECIALS.get(i) else { return };
        let doc = self.doc();
        if !doc.insert(text.as_bytes()) {
            doc.status = crate::editor::unsupported::NO_ROOM;
        }
    }
}

impl Editor {
    /// The answer to a key an overlay takes, or None for the document's.
    pub(super) fn overlay_key(&mut self, e: &InputEvent) -> Option<EventOutcome> {
        if !e.is_key_down() {
            return None;
        }
        if let Some(panel) = self.panel {
            let rows = if panel == Panel::Special { SPECIALS.len() } else { 0 };
            match panel_key(rows, self.kb_row, e.code) {
                PanelKey::Hold(r) => self.kb_row = r,
                PanelKey::Pick(i) => {
                    self.panel = None;
                    self.insert_special(i);
                }
                PanelKey::Close => self.panel = None,
            }
            return Some(EventOutcome::Repaint);
        }
        match menu_key(self.mb_open, self.kb_row, e.code) {
            Keyed::Pass => return None,
            Keyed::Open(t, r) => (self.mb_open, self.kb_row) = (Some(t), r),
            Keyed::Closed => (self.mb_open, self.kb_row) = (None, None),
            Keyed::Run(t, r) => {
                (self.mb_open, self.kb_row) = (None, None);
                self.run_menu_row(t, r);
            }
        }
        Some(EventOutcome::Repaint)
    }
}
