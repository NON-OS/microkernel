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
//! A run taken up after a crash allows each agent only what its log left it
//! to pay, though the keyring of the new forge has never heard of what was paid.

use std::panic::{catch_unwind, AssertUnwindSafe};

use agent_forge::purse::{HostKeyring, Keyring, Machine, Signed, Statement};
use agent_graph::event::Event;
use agent_graph::Unit;
use nonos_allowance::{Allowance, Ask, Refusal};

use super::resume_tests::go_paying;
use crate::project::{config, log, script, GOOD};
use crate::scratch::Scratch;

/// A keyring whose machine goes down when asked to pay again after it has
/// paid: the first payment is made and in the log, the change it paid for
/// not yet merged.
struct DownAfterPaying(HostKeyring, bool);

impl Keyring for DownAfterPaying {
    fn allow(&mut self, a: Allowance, for_ms: u64) -> Result<(), Refusal> {
        self.0.allow(a, for_ms)
    }
    fn revoke(&mut self, agent: &[u8; 32]) -> Result<(), Refusal> {
        self.0.revoke(agent)
    }
    fn spend(&mut self, agent: &[u8; 32], ask: &Ask) -> Result<(), Refusal> {
        if self.1 {
            panic!("the machine went down");
        }
        let paid = self.0.spend(agent, ask);
        self.1 = paid.is_ok();
        paid
    }
    fn sign_statement(&mut self, m: &Machine, s: &Statement) -> Result<Signed, String> {
        self.0.sign_statement(m, s)
    }
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_resumed_agent_may_pay_only_what_its_log_left_it() {
    let s = Scratch::new("resume-pay");
    let mut cfg = config(false);
    cfg.limit.set(Unit::Nox, 40);
    cfg.pay = vec![[0xA1; 20]];
    let shop = "a1".repeat(20);
    let mut first = script(&[&format!("SPEND 30 {shop}\nSPEND 1 {shop}\n{GOOD}")]);
    let mut down = DownAfterPaying(HostKeyring::default(), false);
    let crashed =
        catch_unwind(AssertUnwindSafe(|| go_paying(&mut first, s.path(), false, &cfg, &mut down)));
    assert!(crashed.is_err());
    // A new forge process: its keyring has never heard of the 30 paid.
    let mut second = script(&[&format!("SPEND 20 {shop}\nSPEND 10 {shop}\n{GOOD}")]);
    let o = go_paying(&mut second, s.path(), true, &cfg, &mut HostKeyring::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped);
    let spends: Vec<(u64, bool)> = log(s.path())
        .iter()
        .filter_map(|r| match r.event {
            Event::Spend { amount, granted, .. } => Some((amount, granted)),
            _ => None,
        })
        .collect();
    assert_eq!(spends, [(30, true), (20, false), (10, true)]);
}
