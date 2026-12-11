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

use agent_forge::purse::HostKeyring;
use agent_graph::event::Event;
use agent_graph::Unit;

use super::resume_tests::{go_paying, Crash};
use crate::project::{config, log, script, BAD, GOOD};
use crate::scratch::Scratch;

#[test]
fn a_resumed_agent_may_pay_only_what_its_log_left_it() {
    let s = Scratch::new("resume-pay");
    let mut cfg = config(false);
    cfg.limit.set(Unit::Nox, 40);
    cfg.pay = vec![[0xA1; 20]];
    let shop = "a1".repeat(20);
    let pays = |n: u32| format!("SPEND {n} {shop}\n{BAD}");
    let mut first = script(&[&pays(30), GOOD]);
    let crashed = catch_unwind(AssertUnwindSafe(|| {
        go_paying(
            &mut Crash { inner: &mut first, left: 3 },
            s.path(),
            false,
            &cfg,
            &mut HostKeyring::default(),
        )
    }));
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
