// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The process of the REPL: started with its three streams piped, a thread on
//! each of stdout and stderr, and stopped by closing its stdin and ending it.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;

use super::{Live, Repl};

impl Repl {
    pub(super) fn start(&mut self) -> Result<(), &'static str> {
        self.stop();
        let mut child = Command::new(&self.exe)
            .arg("--repl")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Crashed")?;
        let (tx, rx) = channel();
        let out = child.stdout.take().ok_or("Crashed")?;
        let err = child.stderr.take().ok_or("Crashed")?;
        let stdin = child.stdin.take().ok_or("Crashed")?;
        for (is_err, mut pipe) in
            [(false, Box::new(out) as Box<dyn Read + Send>), (true, Box::new(err))]
        {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 1024];
                while let Ok(n @ 1..) = pipe.read(&mut buf) {
                    let _ = tx.send((is_err, Some(buf[..n].to_vec())));
                }
                let _ = tx.send((is_err, None));
            });
        }
        self.live = Some(Live { child, stdin, rx });
        self.read(1, false).map(|_| ())
    }

    pub(super) fn stop(&mut self) {
        if let Some(mut live) = self.live.take() {
            drop(live.stdin);
            let _ = live.child.kill();
            let _ = live.child.wait();
        }
    }
}

/// The REPL ends with its driver.
impl Drop for Repl {
    fn drop(&mut self) {
        self.stop();
    }
}
