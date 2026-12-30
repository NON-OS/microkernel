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

use nonos_app_skeleton::{EventOutcome, InputEvent, KEY_BACKSPACE, KEY_ENTER, KEY_ESC, MOD_CTRL};

use super::ctrl_export::ctrl_export;
use super::ctrl_save::{exists, write_to};
use super::state::{PromptOp, State};

pub(super) fn start(state: &mut State, op: PromptOp) -> EventOutcome {
    state.prompt = Some(op);
    state.overwrite_armed = false;
    // Save As starts from the current path so a small edit is quick. Open
    // starts empty, because opening a different file meant backspacing the
    // whole of the old one first.
    match op {
        PromptOp::Open | PromptOp::Goto | PromptOp::Quick => state.prompt_len = 0,
        PromptOp::Save | PromptOp::Export => {
            state.prompt_path[..state.path_len].copy_from_slice(&state.path[..state.path_len]);
            state.prompt_len = state.path_len;
        }
    }
    state.status = match op {
        PromptOp::Open => b"open path, Enter to load, Esc cancels",
        PromptOp::Save => super::save_words::save_prompt(state.path_len == 0),
        PromptOp::Export => b"export path: .md, .docx or .pdf, Esc cancels",
        PromptOp::Goto => b"go to line, Enter to jump, Esc cancels",
        PromptOp::Quick => b"open file, type part of the name, Esc cancels",
    };
    EventOutcome::Repaint
}

pub(super) fn on_key(state: &mut State, event: InputEvent) -> EventOutcome {
    let Some(op) = state.prompt else { return EventOutcome::Idle };
    match event.code {
        KEY_ESC => {
            // The document keeps the path it had; only the scratch is dropped.
            state.prompt = None;
            state.prompt_len = 0;
            state.status = b"cancelled";
        }
        KEY_BACKSPACE => {
            if state.prompt_len > 0 {
                state.prompt_len -= 1;
            }
            state.overwrite_armed = false;
        }
        KEY_ENTER => {
            state.prompt = None;
            if state.prompt_len == 0 {
                state.status = b"no path given";
                return EventOutcome::Repaint;
            }
            if op == PromptOp::Export {
                let n = state.prompt_len;
                state.prompt_len = 0;
                return ctrl_export(state, n);
            }
            /*
             * Goto moves the caret and touches nothing else, so a line number
             * can never be taken for a path.
             */
            if op == PromptOp::Goto {
                let n = state.prompt_len;
                state.prompt_len = 0;
                return super::goto_prompt::goto(state, n);
            }
            let n = state.prompt_len;
            let target = state.prompt_path[..n].to_vec();
            match op {
                PromptOp::Save => {
                    let same = target[..] == state.path[..state.path_len];
                    /*
                     * Replacing another file is asked once: the prompt stays
                     * open with the name, and Enter again is the answer.
                     */
                    if !same && !state.overwrite_armed && exists(state, &target) {
                        state.prompt = Some(PromptOp::Save);
                        state.overwrite_armed = true;
                        state.status = b"a file with that name exists: Enter again replaces it";
                        return EventOutcome::Repaint;
                    }
                    state.overwrite_armed = false;
                    state.prompt_len = 0;
                    write_to(state, &target);
                }
                /*
                 * Open and Quick never reach here: the shell finishes them,
                 * because only it can choose which tab the file goes into.
                 */
                PromptOp::Open | PromptOp::Quick | PromptOp::Export | PromptOp::Goto => {
                    state.prompt_len = 0;
                }
            }
            return EventOutcome::Repaint;
        }
        code => {
            if event.flags & MOD_CTRL == 0 {
                if let Some(ch) = char::from_u32(code) {
                    if ch.is_ascii_graphic() && state.prompt_len < 255 {
                        state.prompt_path[state.prompt_len] = ch as u8;
                        state.prompt_len += 1;
                        state.overwrite_armed = false;
                    }
                }
            }
        }
    }
    EventOutcome::Repaint
}
