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

//! The agent of a task is allowed to pay when its task starts and loses its
//! allowance when the task merges or ends: a task that starts late finds
//! its whole time ahead of it, and the table of the keyring holds only the tasks
//! under way, so a run of any number of paying tasks can start.

use agent_forge::forge::run_project;
use agent_forge::forge::Order;
use agent_forge::purse::{HostKeyring, Keyring, Machine, Signed, Statement};
use agent_forge::tree::Tree;
use nonos_allowance::{Allowance, Ask, Refusal};

use crate::project::{config, APPROVE, GOOD, KEY, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

const SUB_TEST: &str = "tests/sealed/test_sub.sh";
const SUB: &str = "[ \"$(sh lib/sub.sh 5 3)\" = 2 ]\n";
const SUB_CODE: &str = "FILE: lib/sub.sh\n```\necho $(($1 - $2))\n```\n";
const PLAN: &str =
    "task add the adding script\nwrites add src\nproves add tests/sealed/test_add.sh\n\
task sub the subtracting script\nwrites sub lib\nproves sub tests/sealed/test_sub.sh\n";

/// A keyring that writes down each allowance set and taken away, by the
/// order its agents were first seen in.
#[derive(Default)]
struct Watched {
    inner: HostKeyring,
    seen: Vec<[u8; 32]>,
    said: Vec<String>,
}

impl Watched {
    fn name(&mut self, agent: &[u8; 32]) -> usize {
        match self.seen.iter().position(|a| a == agent) {
            Some(i) => i,
            None => {
                self.seen.push(*agent);
                self.seen.len() - 1
            }
        }
    }
}

impl Keyring for Watched {
    fn allow(&mut self, a: Allowance, for_ms: u64) -> Result<(), Refusal> {
        let n = self.name(&a.agent);
        self.said.push(format!("allow {n}"));
        self.inner.allow(a, for_ms)
    }
    fn revoke(&mut self, agent: &[u8; 32]) -> Result<(), Refusal> {
        let n = self.name(agent);
        self.said.push(format!("revoke {n}"));
        self.inner.revoke(agent)
    }
    fn spend(&mut self, agent: &[u8; 32], ask: &Ask) -> Result<(), Refusal> {
        self.inner.spend(agent, ask)
    }
    fn sign_statement(&mut self, m: &Machine, s: &Statement) -> Result<Signed, String> {
        self.inner.sign_statement(m, s)
    }
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn each_task_is_allowed_from_its_start_to_its_end() {
    let s = Scratch::new("allow-order");
    let mut cfg = config(false);
    cfg.pay = vec![[0xA1; 20]];
    let mut engine = Script::default()
        .answer("planner", PLAN)
        .answer("coder", GOOD)
        .answer("coder", SUB_CODE)
        .answer("reviewer", APPROVE);
    let seals =
        vec![(SEALED.to_string(), TEST.to_string()), (SUB_TEST.to_string(), SUB.to_string())];
    let base = Tree::default();
    let order =
        Order { project: "adder", prompt: PROMPT, seals: &seals, approver: KEY, base: &base };
    let mut keyring = Watched::default();
    let outcome = run_project(&mut engine, &mut keyring, &cfg, &s.path().join("run"), &order);
    let o = outcome.unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped && o.tasks == 2, "{o:?}");
    let said: Vec<&str> = keyring.said.iter().map(String::as_str).collect();
    assert_eq!(&said[..4], ["allow 0", "revoke 0", "allow 1", "revoke 1"]);
    assert!(said[4..].iter().all(|w| w.starts_with("revoke")), "{said:?}");
}
