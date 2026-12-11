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

//! What the editor's proofs drive it with: a catalog with a few commands,
//! flags and files, and a terminal (`Screen`) its output is drawn on.

use crate::screen::Screen;
use nonos_shell::edit::{Caps, Catalog, Colour, Editor, Entry, Event, Kind, Prompt};

/// A catalog of named commands, each with what it takes, and a tree of
/// files.
#[derive(Default)]
pub struct Cat {
    pub commands: Vec<(Vec<u8>, Kind, Vec<u8>)>,
    pub args: Vec<(Vec<u8>, Vec<Entry>)>,
    /// Paths, directories ending in `/`.
    pub files: Vec<Vec<u8>>,
    pub vars: Vec<Vec<u8>>,
    /// Whether this host has files at all.
    pub has_files: bool,
}

impl Cat {
    pub fn usual() -> Self {
        let cmd = |n: &str, k: Kind, a: &str| (n.as_bytes().to_vec(), k, a.as_bytes().to_vec());
        Cat {
            commands: vec![
                cmd("echo", Kind::Builtin, "print its words"),
                cmd("exit", Kind::Builtin, "end the session"),
                cmd("help", Kind::Builtin, "explain a command"),
                cmd("history", Kind::Builtin, "the lines run"),
                cmd("hash", Kind::Builtin, "digest a file"),
                cmd("grep", Kind::Filter, "keep matching lines"),
                cmd("if", Kind::Keyword, ""),
                cmd("then", Kind::Keyword, ""),
                cmd("fi", Kind::Keyword, ""),
                cmd("calculator", Kind::App, "open Calculator"),
                cmd("image-viewer", Kind::App, "open Image Viewer"),
            ],
            args: vec![(
                b"hash".to_vec(),
                vec![
                    Entry::new(b"--sha256", Kind::Argument, b"SHA-256"),
                    Entry::new(b"--sha512", Kind::Argument, b"SHA-512"),
                    Entry::new(b"--blake3", Kind::Argument, b"BLAKE3"),
                ],
            )],
            files: [
                "notes.txt",
                "notebook/",
                "notebook/a.md",
                "my file",
                ".hidden",
                "src/",
                "src/main.rs",
            ]
            .iter()
            .map(|f| f.as_bytes().to_vec())
            .collect(),
            vars: vec![b"HOME".to_vec(), b"HOST".to_vec(), b"PATH".to_vec()],
            has_files: true,
        }
    }
}

impl Catalog for Cat {
    fn commands(&self, out: &mut Vec<Entry>) {
        out.extend(self.commands.iter().map(|(n, k, a)| Entry::new(n, *k, a)));
    }

    fn arguments(&self, command: &[u8], out: &mut Vec<Entry>) {
        for (c, a) in &self.args {
            if c == command {
                out.extend(a.iter().cloned());
            }
        }
    }

    fn list_dir(&self, dir: &[u8], out: &mut Vec<(Vec<u8>, bool)>) -> bool {
        if !self.has_files {
            return false;
        }
        let prefix: Vec<u8> = if dir.is_empty() { Vec::new() } else { [dir, b"/"].concat() };
        for f in &self.files {
            let Some(rest) = f.strip_prefix(&prefix[..]) else { continue };
            let is_dir = rest.ends_with(b"/");
            let name = rest.strip_suffix(b"/").unwrap_or(rest);
            if !name.is_empty() && !name.contains(&b'/') {
                out.push((name.to_vec(), is_dir));
            }
        }
        true
    }

    fn exists(&self, path: &[u8]) -> Option<bool> {
        if !self.has_files {
            return None;
        }
        Some(self.files.iter().any(|f| f == path || f.strip_suffix(b"/") == Some(path)))
    }

    fn vars(&self, out: &mut Vec<Vec<u8>>) {
        out.extend(self.vars.iter().cloned());
    }
}

/// An editor drawing on a screen.
pub struct Term {
    pub ed: Editor,
    pub screen: Screen,
    pub cat: Cat,
    pub now: u64,
    pub events: Vec<Event>,
    /// Every byte the editor wrote.
    pub wrote: Vec<u8>,
}

pub fn prompt() -> Prompt {
    Prompt {
        user: b"user".to_vec(),
        host: b"nonos".to_vec(),
        cwd: b"~/src".to_vec(),
        ..Prompt::default()
    }
}

impl Term {
    pub fn new(cols: u16, rows: u16) -> Self {
        let caps = Caps { utf8: true, colour: Colour::Rgb, cols, rows };
        let mut ed = Editor::new(caps);
        ed.set_prompt(prompt());
        Term {
            ed,
            screen: Screen::new(cols as usize, rows as usize),
            cat: Cat::usual(),
            now: 1_000,
            events: Vec::new(),
            wrote: Vec::new(),
        }
    }

    fn take(&mut self, out: Vec<u8>, ev: Vec<Event>) {
        self.screen.feed(&out);
        self.wrote.extend_from_slice(&out);
        self.events.extend(ev);
    }

    /// Start reading a line.
    pub fn read(&mut self) -> &mut Self {
        let mut out = Vec::new();
        let ev = self.ed.read_line(&self.cat, &mut out);
        self.take(out, ev);
        self
    }

    /// The terminal sends `bytes`.
    pub fn send(&mut self, bytes: &[u8]) -> &mut Self {
        self.now += 1;
        let mut out = Vec::new();
        let ev = self.ed.feed(bytes, self.now, &self.cat, &mut out);
        self.take(out, ev);
        self
    }

    pub fn typed(&mut self, s: &str) -> &mut Self {
        self.send(s.as_bytes())
    }

    /// Time passes.
    pub fn wait(&mut self, ms: u64) -> &mut Self {
        self.now += ms;
        let mut out = Vec::new();
        let ev = self.ed.tick(self.now, &self.cat, &mut out);
        self.take(out, ev);
        self
    }

    pub fn resize(&mut self, cols: u16, rows: u16) -> &mut Self {
        let mut out = Vec::new();
        self.ed.resize(cols, rows, &self.cat, &mut out);
        self.screen.cols = cols as usize;
        self.screen.rows = rows as usize;
        for l in self.screen.lines.iter_mut().chain(self.screen.styles.iter_mut()) {
            l.resize(cols as usize, String::new());
        }
        self.screen.col = self.screen.col.min(cols as usize - 1);
        self.take(out, Vec::new());
        self
    }

    pub fn above(&mut self, bytes: &[u8]) -> &mut Self {
        let mut out = Vec::new();
        self.ed.print_above(bytes, &self.cat, &mut out);
        self.take(out, Vec::new());
        self
    }

    /// The finished lines so far, taken.
    pub fn lines(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        self.events.retain(|e| match e {
            Event::Line(l) => {
                out.push(String::from_utf8_lossy(l).into_owned());
                false
            }
            _ => true,
        });
        out
    }

    pub fn shown(&self) -> Vec<String> {
        self.screen.shown()
    }

    /// The text the cursor is on, from the cursor to the row's end.
    pub fn at_cursor(&self) -> String {
        let (r, c) = (self.screen.row, self.screen.col);
        self.screen.lines[r][c..].concat()
    }
}
