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

//! The kinds of the agent feed round-trip byte for byte, sit at the numbers and
//! sizes abi/event_log_agents.toml gives them, read from the table itself.

use agent_forge::nevl::{read_feed, Feed};

use super::feed_table::table;

fn every() -> Vec<Feed> {
    let long = "é".repeat(512);
    vec![
        Feed::Agent {
            agent: 3,
            role: 1,
            engine: 1,
            model: [1; 32],
            adapter: [0; 32],
            boxed: [2; 32],
            spend_limit: 1_000_000_000_000_000_000,
            name: "qwen2.5-coder-7b".into(),
        },
        Feed::Plan {
            tasks: 2,
            planned: true,
            graph: [3; 32],
            seal_root: [4; 32],
            goal: "a slugify function".into(),
        },
        Feed::Attempt { task: 7, agent: 1, attempt: 2, base: [5; 32] },
        Feed::Tokens {
            task: 7,
            agent: 1,
            role: 1,
            attempt: 2,
            session: 0x0102_0304_0506_0708,
            first: true,
            last: false,
            text: long,
        },
        Feed::Writing { task: 7, agent: 1, attempt: 2, path: "src/slug.py".into() },
        Feed::Landed {
            task: 7,
            agent: 1,
            attempt: 2,
            files: 3,
            added: 40,
            removed: 7,
            diff: [6; 32],
            tree: [7; 32],
        },
        Feed::Review {
            task: 7,
            agent: 3,
            attempt: 2,
            verdict: 1,
            reason: "it hard-codes the answers".into(),
        },
        Feed::Spend { task: 7, agent: 1, tokens: 12_345, wall_ms: 67_890, nox: u128::MAX },
        Feed::Refused {
            task: 7,
            agent: 1,
            attempt: 2,
            what: 0,
            path: "lib/x.sh".into(),
            reason: "outside the task's folders".into(),
        },
        Feed::PlanTask { task: 3, parent: 1, role: 1, title: "the lexer".into() },
        Feed::TestCase {
            task: 7,
            attempt: 2,
            sealed: true,
            result: 2,
            duration_ms: 31,
            name: "tests/sealed/test_slug.py".into(),
        },
    ]
}

#[test]
fn every_kind_round_trips_at_the_tables_number_and_size() {
    let table = table();
    assert_eq!(table.len(), every().len(), "one record per kind in the table");
    for (f, (number, fixed, texts)) in every().iter().zip(&table) {
        assert_eq!(f.kind(), *number);
        let body = f.body();
        let text_bytes: usize = match f {
            Feed::Agent { name, .. } => name.len(),
            Feed::Plan { goal, .. } => goal.len(),
            Feed::Tokens { text, .. } => text.len(),
            Feed::Writing { path, .. } => path.len(),
            Feed::Review { reason, .. } => reason.len(),
            Feed::Refused { path, reason, .. } => path.len() + reason.len(),
            Feed::TestCase { name, .. } => name.len(),
            Feed::PlanTask { title, .. } => title.len(),
            _ => 0,
        };
        assert_eq!(body.len(), fixed + 2 * texts + text_bytes, "{f:?}");
        assert_eq!(read_feed(f.kind(), &body), Some(Ok(f.clone())));
    }
}
