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

//! How the capsule wires a paste: read from its own sources, since the
//! clipboard and the shell's jobs are not on the host.

const SRC: &str = "../capsule_terminal/src/";

fn src(path: &str) -> String {
    let at = alloc::format!("{}/{SRC}{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{at}: {e}"))
}

/// The body of `fn name` in `text`, up to the next line that closes one.
fn body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text.find(&alloc::format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let end = text[at..].find("\n}\n").map_or(text.len(), |e| at + e);
    &text[at..end]
}

#[test]
fn copy_and_paste_keys_are_ctrl_shift_c_and_v() {
    let clip = src("event/clip.rs");
    let keys = body(&clip, "clip_key");
    assert!(keys.contains("MOD_CTRL | MOD_SHIFT"));
    assert!(keys.contains("'c' if state.sel.is_some() => Some(copy_selection(state))"));
    assert!(keys.contains("'v' if state.fg_running => Some(super::paste_program::paste_to_program"));
    // At the prompt Ctrl+V with or without Shift, and Shift+Insert, paste.
    let ctrl = src("event/on_ctrl.rs");
    assert!(ctrl.contains("CTRL_V | CTRL_V_LO => Some(paste_clipboard(state))"));
    assert!(ctrl.contains("CTRL_C | CTRL_C_LO if shift => Some(copy_line(state))"));
    assert!(
        src("event/on_key.rs").contains("return super::paste_clipboard::paste_clipboard(state);")
    );
}

#[test]
fn a_paste_at_the_prompt_runs_nothing_by_itself() {
    let paste = src("event/paste_clipboard.rs");
    let f = body(&paste, "paste_clipboard");
    assert!(f.contains("plan(&buf, LINE_MAX)"));
    assert!(f.contains("Plan::Lines(lines) => super::paste_lines::ask(state, lines)"));
    assert!(f.contains("state.line.paste(&line)"));
    assert!(!f.contains("on_enter") && !f.contains("run_line"));
    let ask = body(&src("event/paste_lines.rs"), "ask").to_owned();
    assert!(ask.contains("state.paste.ask = Some(lines)") && !ask.contains("run_next"));
}

#[test]
fn the_question_takes_the_next_key_first() {
    let first = body(&src("event/key_first.rs"), "key_first").to_owned();
    let asked = first.find("state.paste.asking()").expect("the question is asked first");
    assert!(asked < first.find("clip_key").expect("then copy and paste"));
    assert!(first.contains("super::paste_lines::answer(state, &event)"));
    let lines = src("event/paste_lines.rs");
    let answer = body(&lines, "answer");
    // Shift or Ctrl alone is no answer; Enter runs, anything else does not.
    let modifier = answer.find("key_of(event).is_none()").expect("a modifier waits");
    let taken = answer.find("state.paste.ask.take()").expect("the lines are taken once");
    assert!(modifier < taken);
    assert!(answer.contains("if event.code != KEY_ENTER {"));
    assert!(answer.contains("none of the {} ran."));
    assert!(answer.contains("state.paste.queue = lines.into();"));
}

#[test]
fn each_line_waits_for_the_prompt_and_ctrl_c_stops_the_rest() {
    let lines = src("event/paste_lines.rs");
    let next = body(&lines, "run_next");
    let gate = next.find("if state.fg_running {").expect("waits on a running program");
    assert!(gate < next.find("pop_front()").expect("one line at a time"));
    assert!(next.contains("super::on_enter(state)"));
    assert!(next.contains("state.paste.queue.clear();"), "exit ends the rest");
    let tick = src("term/terminal/app_impl_on_tick.rs");
    assert!(tick.contains("crate::event::paste_tick(self.cur())"));
    let stop = body(&lines, "stop");
    assert!(stop.contains("state.paste.queue.clear();"));
    let ctrl_c = src("event/interrupt.rs");
    assert_eq!(ctrl_c.matches("super::paste_lines::stop(state);").count(), 2, "both ways it stops");
}

#[test]
fn a_program_gets_the_paste_cleaned_too() {
    let program = src("event/paste_program.rs");
    let f = body(&program, "paste_to_program");
    let cleaned = f.find("super::paste_clean::clean(").expect("cleaned first");
    assert!(cleaned < f.find("line_count(&text) > 1").expect("then counted"));
    let to = body(&program, "deliver");
    assert!(to.contains("reads_raw(") && to.contains("state.cooked.char("));
    assert!(to.contains("encode_paste(text,"), "what is sent is the cleaned text");
}

#[test]
fn many_lines_into_a_program_are_asked_about_once() {
    let program = src("event/paste_program.rs");
    let f = body(&program, "paste_to_program");
    let asks = f.find("return super::paste_lines::ask_program(state, text);").expect("asks");
    assert!(asks < f.find("deliver(state, &text)").expect("one line goes straight in"));
    let lines = src("event/paste_lines.rs");
    let ask = body(&lines, "ask_program");
    assert!(ask.contains("Paste {n} lines into this program?"));
    assert!(ask.contains("state.paste.program = Some(text)") && !ask.contains("deliver"));
    let answer = body(&lines, "answer");
    let modifier = answer.find("key_of(event).is_none()").expect("a modifier waits");
    let taken = answer.find("state.paste.program.take()").expect("taken once");
    assert!(modifier < taken);
    assert!(answer.contains("if event.code == KEY_ENTER {\n            return super::paste_program::deliver(state, &text);"));
    assert!(answer.contains("paste: nothing was pasted."));
    // The question holds the next key whichever paste it is about.
    assert!(lines.contains("self.ask.is_some() || self.program.is_some()"));
    assert!(body(&src("event/key_first.rs"), "key_first").contains("if state.paste.asking() {"));
    // A program that ended while the question waited gets nothing.
    let to = body(&program, "deliver");
    let gate = to.find("if !state.fg_running || !takes_input(state) {").expect("checked again");
    assert!(gate < to.find("send(state").expect("before anything is sent"));
}

/// A paste is the whole clipboard entry or nothing: the Terminal takes as
/// much as one entry holds, and a clipboard that says it holds more is
/// refused whole, never cut, so a paste never ends in part of a command.
#[test]
fn a_paste_is_the_whole_clipboard_or_nothing() {
    let clip = std::fs::read_to_string(alloc::format!(
        "{}/../capsule_clipboard/src/protocol/limits.rs",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("clipboard limits");
    assert!(clip.contains("pub const MAX_ENTRY_BYTES: usize = 64 * 1024;"));
    let prompt = src("event/paste_clipboard.rs");
    assert!(prompt.contains("pub(super) const PASTE_MAX: usize = 64 * 1024;"));
    let taken = body(&prompt, "taken");
    let refused = taken.find("if held > n {").expect("a larger clipboard is refused");
    assert!(refused < taken.find("buf.truncate(n);").expect("then kept whole"));
    assert!(taken.contains("nothing was pasted."));
    assert!(body(&prompt, "paste_clipboard").contains("let buf = match taken() {"));
    let program = src("event/paste_program.rs");
    assert!(body(&program, "paste_to_program").contains("super::paste_clipboard::taken()"));
    for (name, text) in [("paste_clipboard", &prompt), ("paste_program", &program)] {
        assert!(!text.contains("clipboard_paste("), "{name} reads only through taken");
    }
}

/// A paste into a program whose input is full is said, and not echoed.
#[test]
fn a_paste_the_program_has_no_room_for_is_said() {
    let program = src("event/paste_program.rs");
    assert!(program.contains("\"paste: the program's input is full; nothing was pasted.\""));
    let to = body(&program, "deliver");
    assert_eq!(to.matches("if !send(state, &").count(), 2, "raw and line readers both");
    let sent = to.find("if !send(state, &fx.send) {").expect("a line reader's paste");
    assert!(sent < to.find("feed_raw(&fx.echo)").expect("echoed after"));
}
