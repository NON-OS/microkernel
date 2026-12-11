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
//! The engine side of the server: requests arrive on a channel from the
//! thread that reads them, up to `parallel` ride the waves at once, each a
//! session of its own, and each is answered when the waves finish it. A
//! the tokens of the request are the same alone or beside others (deterministic
//! mode), so how many share a wave changes only how long each waits.

use crate::ask::{Model, Pending};
use crate::chat::{self, ChatAsk};
use crate::http;
use std::io::Write;
use std::sync::mpsc::{Receiver, TryRecvError};
use tide_abi::EndState;

/// A parsed chat request and where its answer goes.
pub struct Job<W: Write> {
    pub ask: ChatAsk,
    pub out: W,
}

fn send<W: Write>(mut out: W, status: u16, body: &[u8]) {
    // A client gone before its answer loses only that answer.
    if let Err(e) = http::write(&mut out, status, body) {
        eprintln!("tide-serve: an answer could not be sent: {e}");
    }
}

/// Serves until every sender of `jobs` is gone.
pub fn run<W: Write>(m: &mut Model, jobs: &Receiver<Job<W>>, parallel: usize, name: &str) {
    let mut riding: Vec<(Pending, W)> = Vec::new();
    loop {
        while riding.len() < parallel.max(1) {
            let job = if riding.is_empty() {
                match jobs.recv() {
                    Ok(j) => j,
                    Err(_) => return,
                }
            } else {
                match jobs.try_recv() {
                    Ok(j) => j,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            };
            match m.start(&job.ask) {
                Ok(p) => riding.push((p, job.out)),
                Err(why) => send(job.out, 500, &chat::error(&why)),
            }
        }
        if let Err(err) = m.engine.step(&mut *m.runner, None, riding.len()) {
            // The sessions of the wave stay where they were; each request fails
            // rather than wait on a drive that failed.
            for (p, out) in riding.drain(..) {
                if let Err(n) = m.engine.close_session(p.session) {
                    eprintln!("tide-serve: a failed wave's session would not close: errno {n}");
                }
                send(out, 500, &chat::error(&format!("wave: {err:?}")));
            }
            continue;
        }
        let mut still = Vec::with_capacity(riding.len());
        for (mut p, out) in riding.drain(..) {
            let state = match m.engine.poll(p.session, usize::MAX) {
                Ok((got, _, state, _)) => {
                    p.tokens.extend(got);
                    state
                }
                Err(n) => {
                    send(out, 500, &chat::error(&format!("poll: errno {n}")));
                    continue;
                }
            };
            if state == EndState::Running {
                still.push((p, out));
                continue;
            }
            match m.finish(p, state) {
                Ok(reply) => send(out, 200, &chat::answer(&reply, name)),
                Err(why) => send(out, 500, &chat::error(&why)),
            }
        }
        riding = still;
    }
}
