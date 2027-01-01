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
//! The fold at the town hall and the Agora: the treasury moves as the wallet
//! says, and the Agora counts each peer once.

use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn the_treasury_and_the_agora_count_what_they_are_told() {
    let mut c = City::new();
    let w = |op, amount| {
        Event::Wallet(Wallet { op, amount, counterparty: [0; 32], receipt: [0; 32], memo: "" })
    };
    for (op, n) in [
        (WalletOp::Earned, 100),
        (WalletOp::Escrowed, 40),
        (WalletOp::Slashed, 15),
        (WalletOp::Released, 5),
    ] {
        c.apply_event(1, &w(op, n));
    }
    assert_eq!((c.hall.earned, c.hall.escrowed, c.hall.slashed), (100, 20, 15));
    let m = |peer| Event::Message(Message { inbound: true, peer, digest: [0; 32], text: "" });
    c.apply_event(2, &m([1; 32]));
    c.apply_event(3, &m([1; 32]));
    c.apply_event(4, &m([2; 32]));
    assert_eq!((c.agora.peers.len(), c.agora.messages_in), (2, 3));
}

#[test]
fn a_sealed_suite_waits_for_the_owner_until_approved_or_refused() {
    let mut c = City::new();
    let sealed = |n: u8, suite| Event::TestSealed(TestSealed { digest: [n; 32], suite });
    c.apply_event(1, &sealed(1, "wire"));
    c.apply_event(2, &sealed(2, "parser"));
    assert_eq!(c.hall.pending.len(), 2);
    let decide = |n: u8, approved| {
        Event::SealedApproval(SealedApproval { approved, digest: [n; 32], suite: "" })
    };
    c.apply_event(3, &decide(1, true));
    c.apply_event(4, &decide(2, false));
    c.apply_event(5, &decide(9, true));
    assert!(c.hall.pending.is_empty());
    assert_eq!(
        (c.hall.approvals, c.hall.rejections),
        (2, 1),
        "an approval of no pending suite still counts"
    );
}

/// A run the person shipped, or not, over the reviewer, as agent_run
/// writes it: no Terminal line is needed; the town hall counts the
/// decision, and the task and its ship are drawn as for any run.
#[test]
fn a_decision_over_the_reviewer_counts_at_the_hall_and_the_run_is_drawn() {
    for yes in [true, false] {
        let mut c = City::new();
        let digest = [5; 32];
        let suite = match yes {
            true => "calc.py: the person shipped it over the reviewer: no negative cases",
            false => "calc.py: the person did not ship it over the reviewer: no negative cases",
        };
        let outcome = if yes { Outcome::Done } else { Outcome::Refused };
        let title = "add numbers (calc.py)";
        let events = [
            Event::TestSealed(TestSealed { digest: [1; 32], suite: "test_calc.py" }),
            Event::SealedApproval(SealedApproval {
                approved: true,
                digest: [1; 32],
                suite: "test_calc.py",
            }),
            Event::TaskOpen(TaskOpen { task: 1, agent: 1, role: Role::Builder, parent: 1, title }),
            Event::Edit(Edit {
                task: 1,
                agent: 1,
                added: 30,
                removed: 0,
                size: 30,
                path: "calc.py",
            }),
            Event::TestRun(TestRun {
                task: 1,
                passed: 5,
                failed: 0,
                ignored: 0,
                duration_ms: 9,
                sealed: true,
                suite: "test_calc.py",
            }),
            Event::SealedApproval(SealedApproval { approved: yes, digest, suite }),
            Event::TaskClose(TaskClose { task: 1, agent: 1, outcome }),
            Event::BuildDone(BuildDone {
                task: 1,
                ok: yes,
                duration_ms: 0,
                artifact: if yes { digest } else { [0; 32] },
                receipt: [0; 32],
                target: "calc.py",
            }),
        ];
        for (t, e) in events.iter().enumerate() {
            c.apply_event(t as u64 + 1, e);
        }
        assert!(c.hall.pending.is_empty(), "the sealed suite was approved before");
        assert_eq!((c.hall.approvals, c.hall.rejections), if yes { (2, 0) } else { (1, 1) });
        assert_eq!(c.tasks[&1].outcome, Some(outcome));
        let ship = c.ships.last().expect("the end of the run is drawn");
        assert_eq!((ship.ok, ship.target.as_str()), (yes, "calc.py"));
    }
}
