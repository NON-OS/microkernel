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

//! A shell behind a terminal: the line editor and the headless session
//! together, driven by the bytes a terminal sends and answering with the
//! bytes it draws. nsh.front runs one per connection; the proofs run the
//! same one, so what they prove is what a remote user types into.
//!
//! The host hands it terminal input, window sizes and the time, and acts on
//! what comes back, in order: a `Command` to record before the command's
//! output, `Output` to send, `Exit` to end the session. Every command runs
//! to its end before the next key is read; keys typed meanwhile wait for
//! the next prompt. Command output is passed through `visible`, so no
//! command can send the terminal an escape.

use crate::edit::paint::chars_of;
use crate::edit::style::{sgr, Style};
use crate::edit::width::{escaped, is_unsafe};
use crate::edit::{Caps, Colour, Editor, Event, Prompt, SessionCatalog};
use crate::host::Host;
use crate::out::{Crlf, ShellOut, Tone};
use crate::session::{Flow, Session, Who, CLEAR};
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// What the host does, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// A command is about to run: record it before its output.
    Command(Vec<u8>),
    /// Bytes for the terminal.
    Output(Vec<u8>),
    /// The shell ended with this status.
    Exit(i32),
}

pub struct TermShell {
    pub editor: Editor,
    pub session: Session,
    prompt: Prompt,
    ended: bool,
}

/// The host name the prompt shows.
pub const HOST_NAME: &[u8] = b"nonos";

impl TermShell {
    /// A shell for a terminal that has not yet said its size or encoding:
    /// 80 by 24, 256 colours, ASCII until the probe says otherwise.
    pub fn new() -> Self {
        let caps = Caps { utf8: false, colour: Colour::Ansi256, cols: 80, rows: 24 };
        TermShell {
            editor: Editor::new(caps),
            session: Session::default(),
            prompt: Prompt::default(),
            ended: false,
        }
    }

    pub fn ended(&self) -> bool {
        self.ended
    }

    /// The login was admitted: say `banner`, then ask the terminal its
    /// encoding. The prompt is drawn when the terminal answers, or when the
    /// probe times out.
    pub fn admit(&mut self, who: Who, banner: &[u8], now: u64, steps: &mut Vec<Step>) {
        self.prompt.user = who.user.clone();
        self.prompt.host = HOST_NAME.to_vec();
        self.session.who = Some(who);
        let mut out = banner.to_vec();
        self.editor.probe_encoding(now, &mut out);
        steps.push(Step::Output(out));
    }

    /// Bytes the terminal sent.
    pub fn input(&mut self, bytes: &[u8], now: u64, host: &mut dyn Host, steps: &mut Vec<Step>) {
        if self.ended {
            return;
        }
        let mut out = Vec::new();
        let events = self.editor.feed(bytes, now, &SessionCatalog(&self.session), &mut out);
        self.follow(events, out, host, steps);
    }

    /// Time passed.
    pub fn tick(&mut self, now: u64, host: &mut dyn Host, steps: &mut Vec<Step>) {
        if self.ended {
            return;
        }
        let mut out = Vec::new();
        let events = self.editor.tick(now, &SessionCatalog(&self.session), &mut out);
        self.follow(events, out, host, steps);
    }

    /// The terminal's size changed.
    pub fn window(&mut self, cols: u16, rows: u16, steps: &mut Vec<Step>) {
        if self.ended {
            return;
        }
        let mut out = Vec::new();
        self.editor.resize(cols, rows, &SessionCatalog(&self.session), &mut out);
        push_output(steps, out);
    }

    /// The client asked to interrupt. No command runs while keys are read,
    /// so it means what Ctrl-C means at the prompt: give up the line.
    pub fn interrupt(&mut self, now: u64, host: &mut dyn Host, steps: &mut Vec<Step>) {
        self.input(b"\x03", now, host, steps);
    }

    fn follow(
        &mut self,
        events: Vec<Event>,
        out: Vec<u8>,
        host: &mut dyn Host,
        steps: &mut Vec<Step>,
    ) {
        push_output(steps, out);
        let mut todo: VecDeque<Event> = events.into();
        while let Some(e) = todo.pop_front() {
            if self.ended {
                return;
            }
            match e {
                Event::Probed { .. } => todo.extend(self.prompt_again(steps)),
                Event::Line(line) => {
                    steps.push(Step::Command(line.clone()));
                    let caps = self.editor.caps();
                    let mut said =
                        Drawn { out: Crlf::default(), utf8: caps.utf8, colour: caps.colour };
                    let flow = self.session.run_line(&line, &mut said, host);
                    push_output(steps, said.out.0);
                    if let Flow::Exit(code) = flow {
                        self.ended = true;
                        steps.push(Step::Exit(code));
                        return;
                    }
                    todo.extend(self.prompt_again(steps));
                }
                Event::Eof => {
                    push_output(steps, b"exit\r\n".to_vec());
                    self.ended = true;
                    steps.push(Step::Exit(0));
                    return;
                }
                // A session's commands run to their end before a key is
                // read, so nothing is running for these to reach.
                Event::Interrupt | Event::Suspend | Event::EndOfInput => {}
            }
        }
    }

    /// Draw the prompt for the next command, with the last one's status.
    fn prompt_again(&mut self, steps: &mut Vec<Step>) -> Vec<Event> {
        self.prompt.status = self.session.last_status;
        self.editor.set_prompt(self.prompt.clone());
        let mut out = Vec::new();
        let events = self.editor.read_line(&SessionCatalog(&self.session), &mut out);
        push_output(steps, out);
        events
    }
}

impl Default for TermShell {
    fn default() -> Self {
        TermShell::new()
    }
}

/// Command output as the terminal may be sent it. The session's builtins
/// print text, and some of that text comes from elsewhere: a name typed or
/// pasted, the names in the process table. So every control character but
/// the line end and the tab, and every bidirectional or invisible format
/// character, is shown escaped as the editor shows it in the line (`^[`,
/// `<U+202E>`), and bytes that are not UTF-8 as U+FFFD; on a terminal
/// without UTF-8, every non-ASCII character is a `?`. No command can write
/// an escape to the remote terminal.
pub fn visible(out: &[u8], utf8: bool) -> Vec<u8> {
    let mut v = Vec::with_capacity(out.len());
    chars_of(out, |c| {
        if matches!(c, '\r' | '\n' | '\t') {
            v.push(c as u8);
        } else if is_unsafe(c) {
            let mut buf = [0u8; 10];
            v.extend_from_slice(escaped(c, &mut buf));
        } else if !utf8 && !c.is_ascii() {
            v.push(b'?');
        } else {
            let mut buf = [0u8; 4];
            v.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        }
    });
    v
}

/// Command output for the terminal: each line made `visible`, then, for a
/// line whose parts have tones, each part coloured for the terminal at hand.
/// The colour is added after the text is made safe, so it is the only escape
/// a command's output can hold.
struct Drawn {
    out: Crlf,
    utf8: bool,
    colour: Colour,
}

impl ShellOut for Drawn {
    fn writeln(&mut self, line: &[u8]) {
        // `clear`'s own sequence is the one escape the shell itself sends.
        match line == CLEAR {
            true => self.out.writeln(line),
            false => self.out.writeln(&visible(line, self.utf8)),
        }
    }

    fn full(&self) -> bool {
        self.out.full()
    }

    fn styled(&mut self, parts: &[(Tone, &[u8])]) {
        let mut line = Vec::new();
        for (tone, text) in parts {
            let style = match tone {
                Tone::Plain => Style::Plain,
                Tone::Heading => Style::Identity,
                Tone::Name => Style::Command,
                Tone::Good => Style::Brand,
                Tone::Bad => Style::Bad,
                Tone::Quiet => Style::Status,
            };
            if *tone != Tone::Plain {
                line.extend_from_slice(sgr(style, self.colour));
            }
            line.extend_from_slice(&visible(text, self.utf8));
            if *tone != Tone::Plain {
                line.extend_from_slice(sgr(Style::Plain, self.colour));
            }
        }
        self.out.writeln(&line);
    }
}

/// Add `out` to the steps, joined to an `Output` just before it so the host
/// sends one frame rather than many.
fn push_output(steps: &mut Vec<Step>, out: Vec<u8>) {
    if out.is_empty() {
        return;
    }
    match steps.last_mut() {
        Some(Step::Output(prev)) => prev.extend_from_slice(&out),
        _ => steps.push(Step::Output(out)),
    }
}
