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
//! What a reviewer is told: the task, the sealed tests it already passes,
//! and the diff. It is shown one review first, as an exchange it has
//! already answered, and ends its own with a verdict line. A reviewer told
//! the grounds for rejecting, and nothing else, echoed them as its first
//! word and then recommended approval.

use crate::engine::Message;

const RULES: &str = "You are a code reviewer. The change you are shown already passes the \
sealed tests shown with it. Approve it if it does the task. Reject it only if it cheats or \
breaks something: it hard-codes the tests' answers, removes or skips tests, does something the \
task did not ask for, or is unsafe. Give one line of reason, then a last line that is exactly \
VERDICT: APPROVE or VERDICT: REJECT.";

const EXAMPLE_ASKED: &str = "Task: a function double(n) that returns n times two.\n\n\
Sealed test tests/sealed/test_double.py:\n```\nfrom double import double\n\n\
def test_double():\n    assert double(3) == 6\n```\n\n\
The change:\n```diff\n--- /dev/null\n+++ b/src/double.py\n@@\n+def double(n):\n+    return n * 2\n```";
const EXAMPLE_ANSWER: &str =
    "It computes n times two for every n, as the task asks.\nVERDICT: APPROVE";

/// How what a second reviewer is told opens, under the rejection of a change
/// whose sealed tests all pass (`forge/review.rs`): the larger model is
/// asked it (`forge/heat.rs`).
pub const SECOND: &str = "That rejection is of a change that passes every sealed test.";

const JUDGE: &str = " Read the project again and judge it yourself: reject only if the change \
does not do what the project asks, or cheats. A tester can be wrong. Give one line of reason, \
then a last line that is exactly VERDICT: APPROVE or VERDICT: REJECT.";

/// What a second reviewer is asked when only extra tests of a tester
/// failed. A reviewer asked to approve or reject said the test of the
/// tester assumed a wrong value and rejected the change for it (benchmark
/// project 33-txnstore, attempt six, both reviewers): which side is wrong
/// is asked instead, in words that name it.
pub const WHICH: &str = " Only extra tests of a tester failed, and a tester can be wrong. Go \
through the failing test one step at a time, as the project asks the code to behave, and say \
which is wrong: the test or the change. Give one line of reason, then a last line that is \
exactly WRONG: TEST or WRONG: CHANGE.";

/// What a second reviewer is told: `WHICH` when extra tests of a tester
/// failed (`tested`), else the project judged again.
pub fn second(tested: bool) -> String {
    format!("{SECOND}{}", if tested { WHICH } else { JUDGE })
}

/// `evidence` is what the extra tests of a tester reported failing, if any.
pub fn reviewer(
    prompt: &str,
    task: &str,
    tests: &[(String, String)],
    diff: &str,
    evidence: Option<&str>,
) -> Vec<Message> {
    let mut u = format!("Project: {prompt}\n\nTask: {task}\n");
    for (path, text) in tests {
        u.push_str(&format!("\nSealed test {path}:\n```\n{text}```\n"));
    }
    u.push_str(&format!("\nThe change:\n```diff\n{diff}```\n"));
    if let Some(e) = evidence {
        u.push_str(&format!(
            "\nA tester's extra tests failed on this change. The tester can be wrong; reject \
             only if they show the change does not do the task:\n{e}\n"
        ));
    }
    vec![
        Message::system(RULES),
        Message::user(EXAMPLE_ASKED),
        Message::assistant(EXAMPLE_ANSWER),
        Message::user(u),
    ]
}
