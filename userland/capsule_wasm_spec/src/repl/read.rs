// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading the answer of a command: stdout up to its prompts and the answer
//! of MARK, within the timeout. MARK is answered on stderr on Linux and on
//! stdout on NONOS, where a child writes its stderr to its stdout and a stderr
//! pipe of its own ends at once (posix_spawn, nonos_musl spawn.c). So only the
//! end of stdout is a crash. Either way out, a REPL that did not answer is
//! stopped.

use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::{Repl, MARK_ANSWER, PROMPT};

impl Repl {
    /// The text before the first prompt on stdout, then the text of the stderr before
    /// The answer of MARK when `marked`, trimmed.
    pub(super) fn read(&mut self, prompts: usize, marked: bool) -> Result<String, &'static str> {
        let deadline = Instant::now() + self.timeout;
        let (mut out, mut err) = (String::new(), String::new());
        let why = loop {
            let mark_seen = err.contains(MARK_ANSWER) || out.contains(MARK_ANSWER);
            if out.matches(PROMPT).count() >= prompts && (!marked || mark_seen) {
                let said = out.split(PROMPT).next().unwrap_or("");
                let answered = err.split(MARK_ANSWER).next().unwrap_or("");
                return Ok(format!("{said}\n{answered}").trim().to_string());
            }
            let Some(live) = self.live.as_ref() else { break "Crashed" };
            let left = deadline.saturating_duration_since(Instant::now());
            match live.rx.recv_timeout(left.max(Duration::from_millis(1))) {
                Ok((from_err, Some(bytes))) => {
                    let text = String::from_utf8_lossy(&bytes);
                    if from_err {
                        err.push_str(&text)
                    } else {
                        out.push_str(&text)
                    }
                }
                Ok((false, None)) | Err(RecvTimeoutError::Disconnected) => break "Crashed",
                Ok((true, None)) => {}
                Err(RecvTimeoutError::Timeout) if Instant::now() >= deadline => break "Timeout",
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        self.stop();
        Err(why)
    }
}
