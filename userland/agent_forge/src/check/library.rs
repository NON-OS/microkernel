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
//! A pytest report without the source and locals of its frames inside the
//! Python library. A failure that passes through the library, as a socket
//! that refuses a connection, is reported with every frame on the way, and
//! with the locals of each (`-l`): the docstring and the locals of
//! socket.create_connection filled the end of the report that is kept, and
//! the frames of the test and of the code under test were cut out of it
//! (benchmark project 42-todo-api, attempt six). A frame of the library
//! keeps its line `>`, its error lines `E` and the line that names its file;
//! the frames of the test and of the code are kept whole. A test that runs
//! past its time has the stack of each thread printed (faulthandler): each
//! keeps the call it waits in and its frames outside the library, and each
//! thread is written `0x?`, as its id differs from one run to the next.

use std::borrow::Cow;

/// How a printed stack opens the stack of each thread.
const THREAD: [&str; 2] = ["Thread 0x", "Current thread 0x"];

/// `output` with the source and locals of each pytest frame in a file of
/// the Python library left out.
pub fn library(output: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let mut keep = vec![true; lines.len()];
    let mut start = 0;
    for end in 0..=lines.len() {
        if end == lines.len() || lines[end].starts_with("_ _ _ ") {
            frames(&lines[start..end], &mut keep[start..end]);
            start = end + 1;
        }
    }
    stacks(&lines, &mut keep);
    let kept = lines.iter().zip(keep).filter(|(_, k)| *k);
    kept.map(|(l, _)| format!("{}\n", thread(l))).collect()
}

/// Marks each line `  File "path", line N in f` of a printed stack whose
/// file is in the library, or frozen in the interpreter, but the first of
/// its thread: the call the thread waits in.
fn stacks(lines: &[&str], keep: &mut [bool]) {
    let mut first = false;
    for (k, l) in lines.iter().enumerate() {
        if THREAD.iter().any(|h| l.starts_with(h)) {
            first = true;
        } else if let Some(rest) = l.strip_prefix("  File \"") {
            let path = rest.split('"').next().unwrap_or_default();
            let ours = !(of_library(path) || path.starts_with("<frozen"));
            keep[k] = std::mem::take(&mut first) || ours;
        }
    }
}

/// `line` with the id of the thread it opens, if it opens one, written `0x?`.
fn thread(line: &str) -> Cow<'_, str> {
    let opens = THREAD.into_iter().find(|h| line.starts_with(h));
    let Some(head) = opens else { return line.into() };
    let rest = line[head.len()..].trim_start_matches(|c: char| c.is_ascii_hexdigit());
    format!("{head}?{rest}").into()
}

/// Marks the lines of `chunk`, the lines between two frame rules, that
/// belong to a frame of the library: after a line `path:N: in f` that
/// opens one, up to the next line that names a file; and, where the
/// chunk ends a frame of the library with a line `path:N: Error`, every
/// line before it but the `>` and `E` lines.
fn frames(chunk: &[&str], keep: &mut [bool]) {
    let mut inside = false;
    for (k, l) in chunk.iter().enumerate() {
        if let Some((path, rest)) = located(l) {
            inside = of_library(path) && rest.starts_with("in ");
        } else if l.starts_with('=') {
            inside = false;
        } else if inside {
            keep[k] = false;
        }
    }
    let Some(last) = chunk.iter().rposition(|l| located(l).is_some()) else { return };
    if located(chunk[last]).is_some_and(|(path, rest)| of_library(path) && !rest.starts_with("in "))
    {
        for (k, l) in chunk[..last].iter().enumerate() {
            if !l.starts_with('>') && !l.starts_with("E ") {
                keep[k] = false;
            }
        }
    }
}

/// (path, what follows) of a line `path:N: ...` that names the file of a frame.
fn located(line: &str) -> Option<(&str, &str)> {
    let (path, rest) = line.split_once(':')?;
    let (n, rest) = rest.split_once(": ")?;
    let named = !path.contains(' ') && n.bytes().all(|b| b.is_ascii_digit());
    (named && !n.is_empty()).then_some((path, rest))
}

/// Whether `path` is a file of the Python library or of a package installed
/// beside it.
fn of_library(path: &str) -> bool {
    path.contains("/lib/python3")
}
