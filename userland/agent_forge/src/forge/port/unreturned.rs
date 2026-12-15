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

//! A function a test calls that never returns to it. A start_server that
//! serves, or waits for its stop, before it returns holds the test until it
//! runs out of time, with no error (benchmark project 46-counter-service,
//! attempts two and four: start_server waited in a loop for the stop it was
//! to hand back). Only a test that hung is read: the dump of its threads
//! must hold a frame of a written file, called by a frame of a test, that is
//! not reading, as a client waiting for its reply is (`unended`). The files
//! of the coder are read as text, never run. A function held at the head
//! of a `with` block of an executor is told why: the end of that block
//! waits for each task started in it (the same project, attempts two, four
//! and six of a later run, each told only to return). So is one held at a
//! join of a thread blocked in accept(): closing the socket does not wake
//! it (47-calc-rpc, attempt two of the same run, its stop never returned).
//! A line in accept() is no such read: a client never waits there, a
//! server loop does (44-line-server, attempt six of a later run, ran its
//! accept loop in start_server and was told nothing). One held at a join
//! while another thread serves is told to shut the server down first
//! (46-counter-service, attempt five of the same run: its stop was
//! `lambda: thread.join()`, told only to return).

mod addressed;
mod bare;
mod counted;
mod joined;

use super::unended::{frame, written};
use crate::tree::Change;

/// Why a function held at the head of a `with` block of an executor never
/// returns.
const POOLED: &str = " The end of a with block of an executor waits for each task started \
                      in it, so it never ends while the server runs: start the server in \
                      threading.Thread(target=..., daemon=True), in no with block.";

/// Why a function held at a join of a thread blocked in accept() never
/// returns.
const ACCEPTING: &str = " It waits for a thread still blocked in accept(), and closing a \
                         listening socket does not wake an accept() in another thread, so \
                         that thread never ends. Before close(), call \
                         shutdown(socket.SHUT_RDWR) on the socket, or give it a timeout \
                         (settimeout(0.5)) and check the stop between accepts.";

/// Why a function held at a join while a thread serves never returns.
const SERVING: &str = " It waits for the thread that runs serve_forever, which ends only once \
                       server.shutdown() is called: call server.shutdown(), then \
                       server.server_close(), and join the thread after them.";

const READS: [&str; 3] = ["readline(", "recv(", "read("];

/// For each function of a written file a hung test called and that was
/// still running, a sentence for the next attempt.
pub fn unreturned(changes: &[Change], report: &str) -> String {
    let lines: Vec<&str> = report.lines().collect();
    let accepting = lines.iter().filter_map(|l| frame(l)).any(|(_, _, f)| f == "accept");
    let serving = lines
        .iter()
        .filter_map(|l| frame(l))
        .any(|(p, _, f)| f == "serve_forever" || (f == "select" && p.ends_with("/selectors.py")));
    let mut out = String::new();
    for pair in lines.windows(2) {
        let (Some((path, n, function)), Some((caller, at, _))) = (frame(pair[0]), frame(pair[1]))
        else {
            continue;
        };
        let Some((_, test)) = caller.split_once("/tests/") else { continue };
        let Some((c, code)) = written(changes, path, n) else { continue };
        if c.path.starts_with("tests/") || READS.iter().any(|r| code.contains(r)) {
            continue;
        }
        let note = format!(
            "\nThe test hung in its call to {function} (tests/{test}, line {at}): {function} \
             never returned, and was still at {}, line {n}: `{code}`. {function} must return to \
             the test: run what goes on in a thread it starts, and return.{}\n",
            c.path,
            match (code.contains("Executor("), code.contains(".join(")) {
                (true, _) => POOLED,
                (_, true) if accepting => ACCEPTING,
                (_, true) if serving => SERVING,
                _ => "",
            }
        );
        if !out.contains(&note) {
            out.push_str(&note);
        }
    }
    out + &joined::joined(changes, report, serving)
        + &bare::bare(changes, report)
        + &counted::counted(changes, report)
        + &addressed::addressed(changes, report)
}
