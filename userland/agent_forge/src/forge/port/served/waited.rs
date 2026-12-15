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

//! A request the server never answered. A test that reads the answer to
//! what it sent times out when no line comes, and the report shows only a
//! TimeoutError in the library, which names no line of the code (benchmark
//! project 50-pubsub, attempts four to six of a run: PUB to a topic with no
//! subscriber sent nothing, as the OK sat inside `if topic in subscribers:`,
//! and each attempt was told only that the error was the same). When a test
//! timed out at an assertion on an answer, the request its last send gave
//! and the answer the assertion wants are named.

mod guarded;

use crate::tree::Change;

/// What the report holds when a read waited past its timeout.
const TIMED_OUT: &str = "TimeoutError";

/// The request the test sent last before the assertion it timed out at, and
/// the answer that assertion wants, as a note, with each line of the code
/// that sends that answer only inside an `if` with no else; nothing
/// otherwise.
pub fn waited(changes: &[Change], report: &str) -> String {
    if !report.contains(TIMED_OUT) {
        return String::new();
    }
    let lines: Vec<&str> = report.lines().collect();
    let Some((at, want)) = lines
        .iter()
        .enumerate()
        .find_map(|(i, l)| Some((i, l.strip_prefix('>')?.split_once(" == ")?.1)))
    else {
        return String::new();
    };
    let sent = (lines[..at].iter().rev())
        .take_while(|l| !l.trim_start().starts_with("def test_"))
        .find_map(|l| request(l));
    let Some(sent) = sent else { return String::new() };
    format!(
        "\nThe test sent {sent} and waited for the answer {}, and no line came before its \
         timeout: the server sent nothing for that request. Find the branch that handles it \
         and make every path through it send an answer, the one the test wants included.\n{}",
        want,
        guarded::guarded(changes, want)
    )
}

/// The argument of a `.send(` or `.sendall(` call on a line of the test.
fn request(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once(".send(").or_else(|| line.split_once(".sendall("))?;
    let arg = rest.rsplit_once(')')?.0;
    (!arg.is_empty()).then_some(arg)
}
