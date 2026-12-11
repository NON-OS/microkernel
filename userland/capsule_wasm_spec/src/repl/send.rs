// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One command sent: the REPL started again first when it is not running,
//! with the module it had, then the command and MARK, then its answer read.

use std::io::Write;

use super::{Repl, MARK};

impl Repl {
    /// A command and MARK; the text of the command, trimmed. A REPL that is not
    /// running is started again first, with the module it had.
    pub(super) fn command(&mut self, cmd: &str) -> Result<String, &'static str> {
        let running = self.live.as_mut().is_some_and(|l| matches!(l.child.try_wait(), Ok(None)));
        if !running {
            println!("wasm3: Restarting");
            let module = self.loaded.take();
            self.start()?;
            if let Some(m) = module {
                let _ = self.load(&m);
            }
        }
        let live = self.live.as_mut().ok_or("Crashed")?;
        while live.rx.try_recv().is_ok() {}
        let sent = live
            .stdin
            .write_all(cmd.as_bytes())
            .and_then(|_| live.stdin.write_all(MARK.as_bytes()));
        if sent.and_then(|_| live.stdin.flush()).is_err() {
            self.stop();
            return Err("Crashed");
        }
        self.read(2, true)
    }
}
