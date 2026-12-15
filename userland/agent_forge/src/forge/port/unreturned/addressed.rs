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

//! A function that returns the whole bound address where its caller wants
//! the port. http.client then fails with "Int or String expected", which
//! names no line of the code.

use crate::tree::Change;

const MARKS: [&str; 2] =
    ["Int or String expected", "'tuple' object cannot be interpreted as an integer"];
const ADDRESSES: [&str; 2] = ["server_address", "getsockname()"];

/// Each written return line that gives a bound address with no index, when
/// the report shows a tuple used as a port.
pub fn addressed(changes: &[Change], report: &str) -> String {
    let mut out = String::new();
    if !MARKS.iter().any(|m| report.contains(m)) {
        return out;
    }
    for c in changes.iter().filter(|c| c.path.ends_with(".py") && !c.path.starts_with("tests/")) {
        let Some(after) = c.after.as_deref() else { continue };
        let text = String::from_utf8_lossy(after);
        for (n, line) in text.lines().enumerate() {
            let code = line.trim();
            let Some(ret) = code.strip_prefix("return ") else { continue };
            let Some(whole) = ADDRESSES.iter().find(|a| unindexed(ret, a)) else { continue };
            out.push_str(&format!(
                "\nIn {}, line {}, `{code}` returns {whole}, which is the (host, port) pair, \
                 where the caller wants the port. Return {whole}[1].\n",
                c.path,
                n + 1
            ));
        }
    }
    out
}

fn unindexed(ret: &str, address: &str) -> bool {
    ret.match_indices(address).any(|(at, _)| !ret[at + address.len()..].starts_with('['))
}
