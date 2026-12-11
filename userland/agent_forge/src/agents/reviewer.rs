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

//! What a reviewer is told: the task and the diff, whose tests are already
//! green. It approves or rejects; a reviewer who says neither rejects.

use crate::engine::Message;

const RULES: &str = "You are a code reviewer. The change below already passes its tests. \
Reject it only if it is plainly wrong for the task: it hard-codes test answers, deletes or \
skips tests, does something unrelated, or is unsafe. Otherwise approve it. \
Answer with APPROVE or REJECT on the first line, then one line of reason.";

pub fn reviewer(prompt: &str, task: &str, diff: &str) -> Vec<Message> {
    let u = format!("Project: {prompt}\n\nTask: {task}\n\nThe change:\n```diff\n{diff}```\n");
    vec![Message::system(RULES), Message::user(u)]
}
