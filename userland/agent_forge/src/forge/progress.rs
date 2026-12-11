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

//! What a person watching a build is told: one short line for each step a
//! run records, made from the same feed records and events its logs keep,
//! so the lines and the logs cannot tell two stories.

use agent_graph::event::{Event, Spent, Why};
use agent_graph::Unit;

use crate::nevl::Feed;

/// The line for a feed record, if a person watching would want one.
pub fn feed_line(f: &Feed) -> Option<String> {
    Some(match f {
        Feed::PlanTask { task, title, .. } => format!("task {}: {title}", task + 1),
        Feed::Attempt { task, attempt, .. } => {
            format!("task {}, attempt {attempt}: the coder is writing", task + 1)
        }
        Feed::Writing { path, .. } => format!("  wrote {path}"),
        Feed::Refused { path, reason, .. } => format!("  refused {path}: {reason}"),
        Feed::TestCase { sealed, result, name, .. } => {
            let how = match result {
                0 => "fail",
                1 => "pass",
                _ => "not run",
            };
            let whose = if *sealed { "" } else { " (added by the tester)" };
            format!("  {how}  {name}{whose}")
        }
        Feed::Review { verdict: 0, .. } => "  review: approved".into(),
        Feed::Review { verdict: 1, reason, .. } => format!("  review: rejected: {reason}"),
        Feed::Landed { files, added, removed, .. } => {
            let s = if *files == 1 { "" } else { "s" };
            format!("  merged: {files} file{s}, +{added} -{removed} lines")
        }
        _ => return None,
    })
}

/// The line for an event of task `task`, attempt `attempt`, if a person
/// watching would want one: what the feed records do not already say.
pub fn event_line(task: u16, attempt: u16, e: &Event) -> Option<String> {
    let task = u32::from(task) + 1;
    Some(match e {
        Event::Rewound { why, .. } => {
            let why = match why {
                Why::Red => "the tests failed",
                Why::Rejected => "the reviewer rejected the change",
                Why::Outside => "the change wrote outside the folders of its task",
                Why::Stuck => "the answer held no change that could be applied",
            };
            format!("  put back: {why}")
        }
        Event::Repeat { .. } => "  the same failed change again".into(),
        Event::Exhausted { spent } => {
            let what = match spent {
                Spent::Unit(Unit::Attempts) => "its attempts",
                Spent::Unit(Unit::Tokens) => "its tokens",
                Spent::Unit(Unit::Wall) => "its time",
                Spent::Unit(Unit::Nox) => "its NOX",
                Spent::Loop => "its patience with the same failure",
            };
            format!("task {task} ended after attempt {attempt}: it spent {what}")
        }
        Event::Blocked { dep } => {
            format!("task {task} cannot start: task {} did not merge", u32::from(*dep) + 1)
        }
        Event::Shipped { .. } => "shipped: every task merged, every sealed test passes".into(),
        _ => return None,
    })
}
