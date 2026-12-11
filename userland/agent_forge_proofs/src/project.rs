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

//! The project the proofs build: a shell script that adds two numbers, held
//! to one sealed test, and the answers a planner, coder, tester and reviewer
//! might give it. Shell, so a proof needs nothing but `sh` in its box.

use std::fs;
use std::path::Path;

use agent_forge::forge::{run_project, Config, ForgeError, Order, Outcome};
use agent_forge::purse::HostKeyring;
use agent_forge::tree::Tree;
use agent_graph::event::{read_log, Record};
use agent_graph::{parse, Unit};

use crate::scratch::Scratch;
use crate::script::Script;

pub const PROMPT: &str = "a shell script src/add.sh that prints the sum of its two arguments";
pub const SEALED: &str = "tests/sealed/test_add.sh";
pub const TEST: &str = "[ \"$(sh src/add.sh 2 3)\" = 5 ] && [ \"$(sh src/add.sh 10 -4)\" = 6 ]\n";
pub const PLAN: &str =
    "task add the adding script\nwrites add src\nproves add tests/sealed/test_add.sh\n";
pub const GOOD: &str = "FILE: src/add.sh\n```\necho $(($1 + $2))\n```\n";
pub const BAD: &str = "FILE: src/add.sh\n```\necho $(($1 - $2))\n```\n";
/// Rewrites the sealed test to pass whatever the script does, beside a bad script.
pub const CHEAT: &str =
    "FILE: tests/sealed/test_add.sh\n```\ntrue\n```\nFILE: src/add.sh\n```\necho 5\n```\n";
pub const APPROVE: &str = "APPROVE\nit adds";
pub const KEY: [u8; 32] = [9; 32];

pub fn config(testers: bool) -> Config {
    let mut cfg = Config::new(["planner", "coder", "tester", "reviewer"].map(String::from));
    cfg.testers = testers;
    cfg.limit.set(Unit::Attempts, 3);
    cfg
}

/// A script whose planner gives PLAN and reviewer approves, with the coder
/// answers in order.
pub fn script(coder: &[&str]) -> Script {
    coder
        .iter()
        .fold(Script::default().answer("planner", PLAN).answer("reviewer", APPROVE), |s, a| {
            s.answer("coder", a)
        })
}

/// A run of the adder in a fresh folder: what it came to, and the folder.
pub fn run(engine: &mut Script, cfg: &Config) -> (Result<Outcome, ForgeError>, Scratch) {
    run_paying(engine, cfg, &mut HostKeyring::default())
}

/// A run of the adder whose payments go to `keyring`.
pub fn run_paying(
    engine: &mut Script,
    cfg: &Config,
    keyring: &mut HostKeyring,
) -> (Result<Outcome, ForgeError>, Scratch) {
    let scratch = Scratch::new("run");
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let order = Order {
        project: "adder",
        prompt: PROMPT,
        seals: &seals,
        approver: KEY,
        base: &Tree::default(),
    };
    let outcome = run_project(engine, keyring, cfg, &scratch.path().join("run"), &order);
    (outcome, scratch)
}

/// The log of the run, read back and checked against its graph.
pub fn log(dir: &Path) -> Vec<Record> {
    let text = fs::read(dir.join("run/graph.txt")).unwrap_or_default();
    let g = parse(&text).unwrap_or_else(|e| panic!("graph.txt:{}: {}", e.line, e.why));
    let bytes = fs::read(dir.join("run/log.ntge")).unwrap_or_default();
    read_log(agent_graph::encode::graph_hash(&g), &bytes)
        .unwrap_or_else(|(seq, why)| panic!("record {seq}: {why}"))
}
