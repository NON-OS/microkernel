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

//! Text handed to a socket where it takes bytes. Python says "a
//! bytes-like object is required, not 'str'", and a report cut down to its
//! summary names no line (benchmark project 47-calc-rpc, attempt five of a
//! run: three of four tests passed, the client sent
//! `json.dumps(request) + "\n"` and was told only the TypeError). Each
//! written send or sendall whose argument is built as text and never
//! encoded is named. The files of the coder are read as text, never run.

use crate::tree::Change;

const MARK: &str = "a bytes-like object is required, not 'str'";

/// Each written line that sends text where bytes are wanted, as a note,
/// when the report holds that TypeError; nothing otherwise.
pub fn encoded(changes: &[Change], report: &str) -> String {
    if !report.contains(MARK) {
        return String::new();
    }
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (code, n) in text.lines().map(str::trim).zip(1..) {
            let Some(arg) = [".sendall(", ".send("].iter().find_map(|s| code.split_once(s)) else {
                continue;
            };
            if !textual(arg.1) {
                continue;
            }
            out.push_str(&format!(
                "\nIn {}, line {n}, `{code}` sends text, and a socket takes bytes ({MARK}). \
                 Encode it where it is sent, as sendall((text + \"\\n\").encode()), and \
                 decode what is read, as data.decode().\n",
                c.path
            ));
        }
    }
    out
}

/// Whether a call argument is built as text and never encoded.
fn textual(arg: &str) -> bool {
    let built = ["json.dumps(", "str(", "f\"", "f'", "\"", "'"].iter().any(|s| arg.contains(s));
    let bytes = arg.starts_with("b\"") || arg.starts_with("b'");
    built && !bytes && !arg.contains(".encode(")
}
