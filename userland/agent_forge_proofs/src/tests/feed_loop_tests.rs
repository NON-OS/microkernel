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

//! The agent feed a real run of the loop writes into its NEVL log, read
//! back with the decoder of the feed: every agent and the plan first, then
//! each attempt as it went, the words of a model, each file, each test, the
//! review and the merge.

use std::fs;

use agent_forge::nevl::{read_feed, Feed};

use crate::nevl_read::read;
use crate::project::{config, run, script, BAD, CHEAT, GOOD, PROMPT, SEALED};
use crate::scratch::Scratch;

/// The feed records of the log of a run, in the order they were written.
fn feed(dir: &Scratch) -> Vec<Feed> {
    let log = fs::read(dir.path().join("run/log.nevl")).unwrap_or_default();
    let records = read(&log).unwrap_or_else(|why| panic!("{why}"));
    records
        .iter()
        .filter_map(|r| read_feed(r.2, &r.3))
        .map(|f| f.unwrap_or_else(|why| panic!("{why}")))
        .collect()
}

fn names(feed: &[Feed]) -> Vec<String> {
    feed.iter()
        .map(|f| match f {
            Feed::Agent { .. } => "agent".into(),
            Feed::Plan { .. } => "plan".into(),
            Feed::PlanTask { task, title, .. } => format!("plan_task {task} {title}"),
            Feed::Attempt { attempt, .. } => format!("attempt {attempt}"),
            Feed::Tokens { role, .. } => format!("tokens {role}"),
            Feed::Writing { path, .. } => format!("writing {path}"),
            Feed::Landed { files, added, removed, .. } => {
                format!("landed {files} +{added} -{removed}")
            }
            Feed::Review { verdict, .. } => format!("review {verdict}"),
            Feed::Spend { .. } => "spend".into(),
            Feed::Refused { what, path, .. } => format!("refused {what} {path}"),
            Feed::TestCase { sealed, result, .. } => format!("test {sealed} {result}"),
        })
        .collect()
}

#[test]
fn a_run_feeds_the_city_what_it_did_in_order() {
    let mut engine = script(&[BAD, GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let feed = feed(&dir);
    let want = [
        "agent",
        "agent",
        "agent",
        "agent",
        "plan",
        "plan_task 0 the adding script",
        "attempt 1",
        "tokens 1",
        "spend",
        "writing src/add.sh",
        "spend",
        "test true 0",
        "attempt 2",
        "tokens 1",
        "spend",
        "writing src/add.sh",
        "spend",
        "test true 1",
        "tokens 3",
        "spend",
        "review 0",
        "landed 1 +1 -0",
    ];
    assert_eq!(names(&feed), want);
    let roles: Vec<(u16, u8, &str)> = (feed.iter())
        .filter_map(|f| match f {
            Feed::Agent { agent, role, model, name, .. } => {
                assert_eq!(model, &[0; 32], "a scripted run pins no model");
                Some((*agent, *role, name.as_str()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(roles, [(0, 0, "planner"), (1, 1, "coder"), (2, 2, "tester"), (3, 3, "reviewer")]);
    let Feed::Plan { tasks, planned, goal, .. } = &feed[4] else { panic!("{:?}", feed[4]) };
    assert_eq!((*tasks, *planned, goal.as_str()), (1, true, PROMPT));
    let said: String = (feed.iter())
        .filter_map(|f| match f {
            Feed::Tokens { attempt: 2, role: 1, text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(said, GOOD, "the coder's second answer, as it was given");
    let sessions = feed.iter().filter_map(|f| match f {
        Feed::Tokens { session, .. } => Some(*session),
        _ => None,
    });
    assert!(sessions.into_iter().all(|s| s == 0), "a script is no engine.tide session");
}

#[test]
fn a_long_answer_comes_in_batches_that_join_to_it() {
    let long = format!("{GOOD}{}", "# é and more\n".repeat(200));
    let mut engine = script(&[&long]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let parts: Vec<(bool, bool, String)> = (feed(&dir).into_iter())
        .filter_map(|f| match f {
            Feed::Tokens { role: 1, first, last, text, .. } => Some((first, last, text)),
            _ => None,
        })
        .collect();
    assert!(parts.len() > 2, "{} batches", parts.len());
    assert!(parts.iter().all(|p| p.2.len() <= 1024));
    let flags: Vec<(bool, bool)> = parts.iter().map(|p| (p.0, p.1)).collect();
    let mut want = vec![(false, false); parts.len()];
    want[0].0 = true;
    want[parts.len() - 1].1 = true;
    assert_eq!(flags, want);
    assert_eq!(parts.into_iter().map(|p| p.2).collect::<String>(), long);
}

#[test]
fn a_write_to_a_sealed_test_is_fed_as_refused() {
    let mut engine = script(&[CHEAT, GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let first: Vec<String> = names(&feed(&dir)).into_iter().skip(6).take(6).collect();
    let refused = format!("refused 1 {SEALED}");
    assert_eq!(
        first,
        ["attempt 1", "tokens 1", "spend", refused.as_str(), "writing src/add.sh", "spend"]
    );
}

#[test]
fn only_a_coder_allowed_to_pay_has_a_spend_limit() {
    let limits = |pay: bool| {
        let mut cfg = config(false);
        cfg.limit.set(agent_graph::Unit::Nox, 40);
        if pay {
            cfg.pay = vec![[0xA1; 20]];
        }
        let mut engine = script(&[GOOD]);
        let (outcome, dir) = run(&mut engine, &cfg);
        assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
        (feed(&dir).into_iter())
            .filter_map(|f| match f {
                Feed::Agent { role, spend_limit, .. } => Some((role, spend_limit)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(limits(true), [(0, 0), (1, 40), (2, 0), (3, 0)]);
    assert_eq!(limits(false), [(0, 0), (1, 0), (2, 0), (3, 0)]);
}
