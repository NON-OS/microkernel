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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! What is happening, in one sentence a person reads without knowing the
//! city: the step happening now and who is doing it, or how the work ended.

use alloc::format;
use alloc::string::String;

use super::steps::{by_role, steps, Step};
use super::work::Work;

/// "The 1 test" or "All 3 tests", to start a sentence.
fn all(n: usize) -> String {
    if n == 1 {
        String::from("The 1 test")
    } else {
        format!("All {n} tests")
    }
}

pub fn caption(work: &Work) -> String {
    let s = steps(work);
    let passed = work.cases.iter().filter(|c| c.result == 1).count();
    let failed = work.cases.iter().filter(|c| c.result == 0).count();
    if work.crew.is_empty() {
        return String::from("No agent has started work yet");
    }
    if s[3] == Step::Failed {
        let why = by_role(work, 3).and_then(|r| r.review.as_ref()).map_or("", |v| v.1.as_str());
        return format!("The reviewer turned the change down: {why}");
    }
    if s[2] == Step::Failed {
        return format!("{failed} of {} tests failed, so the coder tries again", passed + failed);
    }
    match s.iter().position(|x| *x == Step::Now) {
        Some(0) => String::from("The planner is reading the goal and laying out the work"),
        Some(1) => match by_role(work, 1).and_then(|c| c.writing.as_deref()) {
            Some(path) => format!("The coder is writing {path}"),
            None => String::from("The coder is thinking about how to write the code"),
        },
        Some(2) => String::from("The tester writes more tests, then every test runs"),
        Some(3) => format!("{} passed. The reviewer is reading the change", all(passed)),
        Some(_) => String::from("The reviewer approved. The change is being merged"),
        None => format!("Shipped: {} passed and the reviewer approved", all(passed).to_lowercase()),
    }
}
