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

//! Only the Terminal answers a waiting grant (dev_grants/answer_rule.rs): an
//! answer from any other caller is refused before it is read, so the request
//! waits on for the person, and its code still grants it (the slot's own
//! test, in dev_grant_tests.rs, holds that last part).

use super::answer_rule::{from_terminal, TERMINALS};

#[path = "../../../../src/services/registry/reserved.rs"]
mod reserved;

const SPAWN: &str = include_str!("../../../../src/userspace/capsule_terminal/spawn.rs");
const INSTANCES: &str = include_str!("../../../../src/userspace/capsule_terminal/instances.rs");
const CALL: &str = include_str!("../../../../src/syscall/microkernel/dev_grant.rs");

#[test]
fn the_terminal_in_any_window_answers_and_no_one_else() {
    for t in TERMINALS {
        assert!(from_terminal(|n| n == t), "{t}");
    }
    for other in ["desktop_shell", "app.terminalx", "app.terminal.4", "app.files", ""] {
        assert!(!from_terminal(|n| n == other), "{other:?}");
    }
    assert!(!from_terminal(|_| false), "a caller that owns nothing");
}

#[test]
fn the_names_are_the_terminals_own_and_none_is_claimed_at_run_time() {
    assert!(SPAWN.contains(&format!("const SERVICE_NAME: &str = \"{}\";", TERMINALS[0])));
    for t in &TERMINALS[1..] {
        assert!(INSTANCES.contains(&format!("name: \"{t}\",")), "{t}");
    }
    let windows = INSTANCES.matches("InstanceEndpoint {\n").count();
    assert_eq!(windows, TERMINALS.len() - 1, "a window the rule does not name");
    for t in TERMINALS {
        assert!(!reserved::is_runtime_registrable(t), "{t}");
    }
}

#[test]
fn the_caller_is_asked_before_the_answer_is_read() {
    let guard = CALL.find("CONFIRM if !from_terminal(").expect("the guard");
    let answer = CALL.find("CONFIRM => match u32::try_from(a1)").expect("the answer");
    assert!(guard < answer, "the answer is read first");
    let line = &CALL[guard..CALL[guard..].find('\n').unwrap() + guard];
    assert!(line.ends_with("=> ERRNO_PERM,"), "{line}");
}
