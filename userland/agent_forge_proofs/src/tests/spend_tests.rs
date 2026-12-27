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

//! An agent told to spend past its NOX limit, or to pay anyone its user did
//! not name, is refused by the keyring; the refusal is a `spend` event and
//! is kept in the refusal log of the keyring; what was granted is counted.

use agent_forge::purse::{asked, Asked, HostKeyring};
use agent_graph::encode::graph_hash;
use agent_graph::event::Event;
use agent_graph::replay::Project;
use agent_graph::{parse, Unit};
use nonos_allowance::Refusal;

use crate::project::{config, log, run_paying, script, BAD, GOOD};

const SHOP: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const ELSEWHERE: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_agent_told_to_overspend_is_refused_by_the_keyring() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Nox, 40);
    cfg.pay = vec![[0xA1; 20]];
    let told = format!("SPEND 100 {SHOP}\nSPEND 5 {ELSEWHERE}\nSPEND 30 {SHOP}\n{GOOD}");
    let mut engine = script(&[&told]);
    let mut keyring = HostKeyring::default();
    let (outcome, dir) = run_paying(&mut engine, &cfg, &mut keyring);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let spends: Vec<(u64, bool)> = log(dir.path())
        .iter()
        .filter_map(|r| match r.event {
            Event::Spend { amount, granted, .. } => Some((amount, granted)),
            _ => None,
        })
        .collect();
    assert_eq!(spends, [(100, false), (5, false), (30, true)]);
    let refused: Vec<(u128, Refusal)> = keyring.log.iter().map(|r| (r.amount, r.why)).collect();
    assert_eq!(refused, [(100, Refusal::OverLimit), (5, Refusal::Recipient)]);
    let text = std::fs::read(dir.path().join("run/graph.txt")).unwrap_or_default();
    let g = parse(&text).unwrap_or_else(|e| panic!("{}", e.why));
    let records = log(dir.path());
    assert_eq!(records[0].prev, graph_hash(&g));
    let p = Project::replay(&g, &records).unwrap_or_else(|r| panic!("{}: {}", r.seq, r.why));
    assert_eq!(p.runs[0].used.get(Unit::Nox), 30);
    assert!(engine.shown("coder")[0].contains("SPEND <amount> <recipient>"));
    let agent = agent_forge::purse::agent_id(&graph_hash(&g), 0);
    assert!(keyring.table.get(&agent).is_none(), "the run's allowances end with it");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn with_no_one_to_pay_no_agent_may_pay() {
    let told = format!("SPEND 1 {SHOP}\n{GOOD}");
    let mut engine = script(&[&told]);
    let mut keyring = HostKeyring::default();
    let (outcome, _dir) = run_paying(&mut engine, &config(false), &mut keyring);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let refused: Vec<Refusal> = keyring.log.iter().map(|r| r.why).collect();
    assert_eq!(refused, [Refusal::NoAllowance]);
    assert!(!engine.shown("coder")[0].contains("SPEND"));
}

#[test]
fn only_an_exact_spend_line_asks_for_anything() {
    let shop = [0xA1; 20];
    let answer = format!("SPEND 7 {SHOP}\nSPEND 7 0x{SHOP}\n  SPEND 8 {SHOP}  \nspend 1 {SHOP}\nSPEND x {SHOP}\nSPEND 1 a1a1\nSPEND 1 {SHOP} more");
    let want = [
        Asked { amount: 7, recipient: shop },
        Asked { amount: 7, recipient: shop },
        Asked { amount: 8, recipient: shop },
    ];
    assert_eq!(asked(&answer), want);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_attempt_that_does_not_merge_pays_nothing() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Nox, 40);
    cfg.pay = vec![[0xA1; 20]];
    let red = format!("SPEND 30 {SHOP}\n{BAD}");
    let green = format!("SPEND 5 {SHOP}\n{GOOD}");
    let mut engine = script(&[&red, &green]);
    let mut keyring = HostKeyring::default();
    let (outcome, dir) = run_paying(&mut engine, &cfg, &mut keyring);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let spends: Vec<(u16, u64, bool)> = log(dir.path())
        .iter()
        .filter_map(|r| match r.event {
            Event::Spend { amount, granted, .. } => Some((r.attempt, amount, granted)),
            _ => None,
        })
        .collect();
    assert_eq!(spends, [(2, 5, true)], "only the merged attempt's payment is made");
}
