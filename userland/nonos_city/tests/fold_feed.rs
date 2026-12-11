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

//! The agents' records, written by the agents' own encoder, fold into the work.

use nonos_agentfeed::Feed;
use nonos_city::world::work::SAID_KEPT;
use nonos_city::City;
use nonos_eventlog::Event;

fn apply(c: &mut City, t: u64, f: Feed) {
    let body = f.body();
    c.apply_event(t, &Event::Unknown { kind: f.kind(), body: &body });
}

fn tokens(text: &str, first: bool, last: bool) -> Feed {
    Feed::Tokens {
        task: 1,
        agent: 1,
        role: 1,
        attempt: 0,
        session: 9,
        first,
        last,
        text: text.into(),
    }
}

#[test]
fn the_goal_the_plan_and_the_crew_fold_in() {
    let mut c = City::new();
    let agent = Feed::Agent {
        agent: 1,
        role: 1,
        engine: 1,
        model: [3; 32],
        adapter: [0; 32],
        boxed: [0; 32],
        spend_limit: 5,
        name: "coder".into(),
    };
    apply(&mut c, 1, agent);
    let plan = Feed::Plan {
        tasks: 2,
        planned: true,
        graph: [1; 32],
        seal_root: [2; 32],
        goal: "a clock".into(),
    };
    apply(&mut c, 2, plan);
    apply(&mut c, 3, Feed::PlanTask { task: 1, parent: u32::MAX, role: 1, title: "face".into() });
    apply(&mut c, 4, Feed::PlanTask { task: 2, parent: 1, role: 2, title: "hands".into() });
    let goal = c.work.goal.as_ref().expect("the goal");
    assert_eq!((goal.text.as_str(), goal.tasks, goal.seal_root), ("a clock", 2, [2; 32]));
    assert_eq!(c.work.plan[&1].parent, None);
    assert_eq!(c.work.plan[&2].parent, Some(1));
    let crew = &c.work.crew[&1];
    assert_eq!((crew.name.as_str(), crew.engine, crew.spend_limit), ("coder", 1, 5));
}

#[test]
fn an_answer_streams_in_and_keeps_its_tail() {
    let mut c = City::new();
    apply(&mut c, 1, tokens("fn main() {", true, false));
    assert_eq!((c.work.crew[&1].said.as_str(), c.work.crew[&1].speaking), ("fn main() {", true));
    apply(&mut c, 2, tokens(" }", false, true));
    assert_eq!((c.work.crew[&1].said.as_str(), c.work.crew[&1].speaking), ("fn main() { }", false));
    assert_eq!(c.work.crew[&1].session, 9);
    for _ in 0..4 {
        apply(&mut c, 3, tokens(&"é".repeat(400), false, false));
    }
    let said = &c.work.crew[&1].said;
    assert!(said.len() <= SAID_KEPT && said.ends_with('é'), "kept {} bytes", said.len());
    apply(&mut c, 4, tokens("new", true, false));
    assert_eq!(c.work.crew[&1].said, "new", "a new answer starts clean");
}

#[test]
fn landing_spend_review_refusal_and_tests_count() {
    let mut c = City::new();
    apply(&mut c, 1, Feed::PlanTask { task: 7, parent: u32::MAX, role: 1, title: "parse".into() });
    apply(&mut c, 2, Feed::Writing { task: 7, agent: 2, attempt: 0, path: "src/p.rs".into() });
    assert_eq!(c.work.crew[&2].writing.as_deref(), Some("src/p.rs"));
    let landed = Feed::Landed {
        task: 7,
        agent: 2,
        attempt: 0,
        files: 1,
        added: 40,
        removed: 3,
        diff: [0; 32],
        tree: [0; 32],
    };
    apply(&mut c, 3, landed);
    assert_eq!((c.work.crew[&2].writing.clone(), c.work.crew[&2].landed), (None, 1));
    assert_eq!((c.work.added, c.work.removed), (40, 3));
    apply(&mut c, 4, Feed::Spend { task: 7, agent: 2, tokens: 900, wall_ms: 12_000, nox: 3 });
    assert_eq!(c.work.spend[&7].tokens, 900);
    apply(
        &mut c,
        5,
        Feed::Review { task: 7, agent: 3, attempt: 0, verdict: 1, reason: "no test".into() },
    );
    assert_eq!(c.work.crew[&3].review, Some((1, "no test".into())));
    let refused = Feed::Refused {
        task: 7,
        agent: 2,
        attempt: 0,
        what: 0,
        path: "/etc".into(),
        reason: "outside".into(),
    };
    apply(&mut c, 6, refused);
    assert_eq!(c.work.crew[&2].refused, 1);
    for result in [1, 1, 0, 2] {
        let case = Feed::TestCase {
            task: 7,
            attempt: 0,
            sealed: true,
            result,
            duration_ms: 5,
            name: "t".into(),
        };
        apply(&mut c, 7, case);
    }
    let t = &c.tasks[&7];
    assert_eq!((t.title.as_str(), t.passed, t.failed, t.tested_ms), ("parse", 2, 1, Some(7)));
}

#[test]
fn a_kind_nobody_knows_is_left_alone() {
    let mut c = City::new();
    let before = c.clone();
    c.apply_event(1, &Event::Unknown { kind: 0x7FFF, body: &[1, 2, 3] });
    assert_eq!(c.work, before.work);
}
