// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! the REPL of wasm3 (`wasm --repl`) as run-spec-test.py drives it: a command,
//! then wait for the "wasm3> " prompt, a crash or a timeout. wasm3 writes its
//! prompt to stdout and its answers to stderr; Python reads the two merged.
//! The stderr of a NONOS child cannot be joined to its stdout pipe, so each command
//! is followed by MARK, a command wasm3 does not know, whose "Error: no such
//! command" ends the answer of that command on stderr: the two streams are read
//! apart and the text of each command is cut where its own stream says.

use std::process::{Child, ChildStdin};
use std::sync::mpsc::Receiver;
use std::time::Duration;

const PROMPT: &str = "wasm3> ";
const MARK: &str = ":nonos-mark\n";
const MARK_ANSWER: &str = "Error: no such command";

pub(super) struct Live {
    pub(super) child: Child,
    pub(super) stdin: ChildStdin,
    /// (from stderr, bytes); None at the end of that stream.
    pub(super) rx: Receiver<(bool, Option<Vec<u8>>)>,
}

pub struct Repl {
    pub(super) exe: String,
    pub(super) timeout: Duration,
    pub(super) live: Option<Live>,
    /// The module loaded last, loaded again after a restart.
    pub(super) loaded: Option<Vec<u8>>,
}

impl Repl {
    pub fn new(exe: &str, timeout: Duration) -> Repl {
        let mut r = Repl { exe: exe.into(), timeout, live: None, loaded: None };
        if let Err(e) = r.start() {
            println!("wasm3: Could not start: {e}");
        }
        r
    }

    pub fn init(&mut self) -> Result<String, &'static str> {
        self.command(":init\n")
    }

    pub fn version(&mut self) -> Result<String, &'static str> {
        self.command(":version\n")
    }

    pub fn load(&mut self, wasm: &[u8]) -> Result<String, &'static str> {
        self.loaded = None;
        let hex: String = wasm.iter().map(|b| format!("{b:02x}")).collect();
        let out = self.command(&format!(":load-hex {}\n{hex}\n", wasm.len()))?;
        self.loaded = Some(wasm.to_vec());
        Ok(out)
    }

    pub fn invoke(&mut self, field: &str, args: &[String]) -> Result<String, &'static str> {
        let mut line = format!(":invoke {field}");
        for a in args {
            line.push(' ');
            line.push_str(a);
        }
        line.push('\n');
        self.command(&line)
    }
}

mod process;
mod read;
mod send;
