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
//! The receipt chain links 1, 2 and 6, as the agent loop gathers them for
//! a shipped project, agree with the records of the run: the graph and seal
//! root of its log, the tree it shipped, an approval time from its event
//! log, every sealed test run once more on the shipped tree, and the event
//! log that covers the run.

use std::fs;

use agent_graph::encode::graph_hash;
use agent_graph::event::Event;
use agent_graph::parse;
use serde_json::Value;

use crate::nevl_read::read;
use crate::project::{config, log, run, script, GOOD, SEALED};

fn h(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shipped_projects_links_agree_with_its_run() {
    let (outcome, s) = run(&mut script(&[GOOD]), &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let dir = s.path().join("run");
    let l: Value = serde_json::from_slice(
        &fs::read(dir.join("package/RECEIPT_LINKS.json")).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let g = parse(&fs::read(dir.join("graph.txt")).unwrap_or_default())
        .unwrap_or_else(|e| panic!("{}", e.why));
    let Some(Event::Shipped { tree, .. }) = log(s.path()).last().map(|r| r.event.clone()) else {
        panic!("not shipped")
    };
    assert_eq!(l["tests"]["graph_hash"].as_str(), Some(h(&graph_hash(&g)).as_str()));
    assert_eq!(l["tests"]["prompt_hash"].as_str(), Some(h(&g.prompt).as_str()));
    assert_eq!(
        (l["tests"]["origin"].as_u64(), l["tests"]["seal_count"].as_u64()),
        (Some(0), Some(1))
    );
    assert_eq!(l["source"]["tree_hash"].as_str(), Some(h(&tree).as_str()));
    let outcomes = l["results"]["outcomes"].as_array().cloned().unwrap_or_default();
    assert_eq!(outcomes.len(), 1);
    assert_eq!(outcomes[0]["path"].as_str(), Some(SEALED));
    assert_eq!(outcomes[0]["result"].as_u64(), Some(1));
    let nevl = fs::read(dir.join("log.nevl")).unwrap_or_default();
    assert_eq!(l["results"]["log_id"].as_str(), Some(h(&nevl[8..24]).as_str()));
    let records = read(&nevl).unwrap_or_else(|e| panic!("{e}"));
    let last = l["results"]["last_seq"].as_u64().unwrap_or(u64::MAX);
    assert!(last < records.len() as u64);
    let start = u64::from_le_bytes(nevl[24..32].try_into().unwrap_or_default());
    let approval = records.iter().find(|r| r.2 == 0x0702).map(|r| start + r.1);
    assert_eq!(l["tests"]["approved_ms"].as_u64(), approval);
}
