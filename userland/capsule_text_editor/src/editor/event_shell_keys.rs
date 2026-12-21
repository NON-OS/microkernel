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
//! The shell's own Ctrl keys, taken before the document sees them because
//! what they move belongs to the shell rather than to the text: the Ctrl+K
//! chord, the file tree, find by name, and new and close tab
//! (event_editor).

use nonos_app_skeleton::{EventOutcome, InputEvent, MOD_CTRL, MOD_SHIFT};

use super::super::app::Editor;
use super::super::state::PromptOp;

impl Editor {
    /// A shell shortcut's answer, or None for the document's key.
    pub(super) fn shell_ctrl(&mut self, event: &InputEvent) -> Option<EventOutcome> {
        if !event.is_key_down() || event.flags & MOD_CTRL == 0 {
            return None;
        }
        // Ctrl+K is a chord prefix, as it is everywhere else: it commits to
        // nothing on its own and the next key decides. Anything other than
        // the keys it leads to clears it and is handled normally, so a
        // mistyped chord costs a keystroke rather than an edit.
        if self.chord_ctrl_k {
            self.chord_ctrl_k = false;
            if matches!(event.code, 0x54 | 0x74) {
                super::super::theme::cycle();
                return Some(EventOutcome::Repaint);
            }
        } else if event.flags & MOD_SHIFT == 0 && matches!(event.code, 0x4B | 0x6B) {
            self.chord_ctrl_k = true;
            return Some(EventOutcome::Repaint);
        }

        // Ctrl+B shows and hides the file tree. It is the shortcut people
        // reach for without looking, and the panel it moves lives on the
        // shell, while the document engine below only knows about text.
        if event.flags & MOD_SHIFT == 0 && matches!(event.code, 0x42 | 0x62) {
            self.sidebar_open = !self.sidebar_open;
            return Some(EventOutcome::Repaint);
        }

        // Ctrl+P finds a file by part of its name. It is caught here
        // because resolving what was typed needs the file tree, which
        // belongs to the shell; the document engine only knows its own
        // text. Opening the prompt is all that happens now, and the Enter
        // that finishes it is intercepted below for the same reason.
        if event.flags & MOD_SHIFT == 0 && matches!(event.code, 0x50 | 0x70) {
            return Some(super::super::path_prompt::start(self.doc(), PromptOp::Quick));
        }

        // Ctrl+N opens an empty document and Ctrl+W closes the one in
        // front. Both act on the tab strip, which is the shell's, not the
        // document's. Ctrl+W is deliberately not bound with Shift, so it
        // cannot be reached by a slip while selecting.
        if event.flags & MOD_SHIFT == 0 && matches!(event.code, 0x4E | 0x6E) {
            self.new_tab();
            return Some(EventOutcome::Repaint);
        }
        if event.flags & MOD_SHIFT == 0 && matches!(event.code, 0x57 | 0x77) {
            let at = self.active;
            self.request_close(at);
            return Some(EventOutcome::Repaint);
        }
        self.close_armed = None;
        None
    }
}
