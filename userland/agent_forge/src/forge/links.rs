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
//! What the agent loop knows of a shipped project receipt chain
//! (abi/receipt_chain.md): link 1, the tests the owner approved; link 2, the
//! tree that passes them; link 6, each sealed test run once more on that
//! tree in the box, with the NEVL log and the records that cover the run.
//! Links 1 and 6 are written as the chain holds them, head and body
//! (package/link-1.nrc, link-6.nrc); the fields of 1, 2 and 6 are also kept
//! readable in package/RECEIPT_LINKS.json.

use std::fs;
use std::io;

use serde_json::{json, Value};

use super::error::ForgeError;
use super::steps::Work;
use crate::check::run_tests;
use crate::engine::Engine;
use crate::jail::Boxed;
use crate::nevl::approved_ms;
use crate::receipt::{link, results_body, tests_body, Origin, Ran, TestsLink, RESULTS, TESTS};
use crate::tree::clear;

fn h(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Writes the links' fields for the green tree of the run, `tree`.
pub fn links<E: Engine>(
    w: &mut Work<E>,
    graph: [u8; 32],
    tree: [u8; 32],
) -> Result<(), ForgeError> {
    let none = || io::Error::new(io::ErrorKind::InvalidData, "log.nevl records no approval");
    let approved = approved_ms(&w.dir.join("log.nevl"))?.ok_or_else(none)?;
    let root = w.rec.project().seal_root;
    let tests = json!({
        "origin": 0, "graph_hash": h(&graph), "prompt_hash": h(&w.graph.prompt),
        "seal_root": h(&root), "seal_count": w.sealed.len(), "approved_ms": approved,
    });
    let source = json!({ "tree_hash": h(&tree), "vcs": 0, "commit": "" });
    let stage = w.dir.join("box");
    clear(&stage)?;
    fs::create_dir_all(&stage)?;
    let wt = w.dir.join("package/tree");
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools: &w.cfg.tools };
    // The seal order of the graph is path byte order, as link 6 lists them.
    let paths: Vec<String> = w.sealed.iter().map(|(p, _)| p.clone()).collect();
    let ran = run_tests(&b, &paths);
    let outcomes: Vec<Value> = ran
        .iter()
        .map(|o| json!({ "path": o.path, "result": u8::from(o.passed), "duration_ms": o.ms }))
        .collect();
    let nevl = w.rec.nevl();
    let results = json!({
        "seal_root": h(&root),
        // The projects of the forge are scripts and modules, built into no ELF;
        // a build that makes one names it in link 3 and here.
        "elf_digest": Value::Null,
        "log_id": h(&nevl.log_id()),
        "first_seq": 0,
        "last_seq": nevl.next_seq().saturating_sub(1),
        "count": outcomes.len(),
        "outcomes": outcomes,
    });
    let out = json!({
        "format": "nonos.forge.receipt-links.v1",
        "tests": tests, "source": source, "results": results,
    });
    fs::write(w.dir.join("package/RECEIPT_LINKS.json"), out.to_string())?;

    let bad = |e: String| io::Error::new(io::ErrorKind::InvalidData, e);
    let one = TestsLink {
        origin: Origin::TaskGraph,
        graph_hash: graph,
        prompt_hash: w.graph.prompt,
        seal_root: root,
        seal_count: w.sealed.len(),
        approved_ms: approved,
    };
    let six: Vec<Ran> = (ran.iter())
        .map(|o| Ran { path: &o.path, ran: o.ran, passed: o.passed, duration_ms: o.ms })
        .collect();
    // No ELF is built, so its digest is zero, as a hash with nothing to
    // cover is in link 1 of the program of a person; a build that makes one
    // writes link 3 and its digest here.
    let seqs = (0, nevl.next_seq().saturating_sub(1));
    let body = results_body(root, [0; 32], nevl.log_id(), seqs, &six).map_err(bad)?;
    fs::write(
        w.dir.join("package/link-1.nrc"),
        link(TESTS, &tests_body(&one).map_err(bad)?).map_err(bad)?,
    )?;
    fs::write(w.dir.join("package/link-6.nrc"), link(RESULTS, &body).map_err(bad)?)?;
    Ok(())
}
