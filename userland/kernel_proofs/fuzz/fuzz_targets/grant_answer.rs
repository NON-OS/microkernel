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

//! Any set of endpoint names a caller owns through who may answer a waiting
//! grant (src/security/dev_grants/answer_rule.rs, as it ships): the caller
//! answers exactly when it owns the Terminal's endpoint or one of its
//! windows', whatever else it owns, and a name that only begins or ends
//! like one of them is not one.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/security/dev_grants/answer_rule.rs"]
mod answer_rule;

use answer_rule::from_terminal;

/// Names near the Terminal's, beside any the input spells.
const NEAR: [&str; 8] = [
    "app.terminal",
    "app.terminal.1",
    "app.terminal.3",
    "app.terminal.4",
    "app.terminal.",
    "app.terminalx",
    "xapp.terminal",
    "desktop_shell",
];

fuzz_target!(|data: &[u8]| {
    let mut owned: Vec<String> = Vec::new();
    for part in data.split(|&b| b == b'\n').take(16) {
        match part.first() {
            Some(&b) if b < 8 => owned.push(NEAR[usize::from(b)].to_string()),
            _ => owned.push(String::from_utf8_lossy(part).into_owned()),
        }
    }
    let owns = |n: &str| owned.iter().any(|o| o == n);
    let expect = owned.iter().any(|o| {
        o == "app.terminal"
            || o.strip_prefix("app.terminal.").is_some_and(|w| ["1", "2", "3"].contains(&w))
    });
    assert_eq!(from_terminal(owns), expect, "{owned:?}");
});
