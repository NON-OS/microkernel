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

//! Notes, and its presses: the pool read with a payment waiting to be
//! inserted, an insert being proved, and the shield's refusal.

use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::shield::pool_plan::CallHead;
use wallet_screen_proofs::wallet::shield::pool_view::PoolView;
use wallet_screen_proofs::wallet::shield::{pool_flow, pool_open};
use wallet_screen_proofs::wallet::state::shield_ui::{
    Kind, Waiting, SHIELD_DEPOSIT, SHIELD_HOME, SHIELD_REVIEW, SHIELD_SEND, SHIELD_WITHDRAW,
};
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_HOME, VIEW_SHIELD};

use crate::side_keys::{click, column, presses};
use crate::side_states::{holding, private_home};

/// The pool read to a block: ETH in three notes with a payment of 0.0012
/// waiting, and NOX in one note, as the shield gave them.
pub fn notes() -> State {
    let mut s = private_home();
    s.view = VIEW_SHIELD;
    s.shield_ui.screen = SHIELD_HOME;
    let mut eth = holding([0; 20], 3_000, 1_200);
    eth.notes = 3;
    let nox = wallet_screen_proofs::wallet::shield::pool_call::contract(1);
    let held = vec![eth, holding(nox, 150_000_000, 0)];
    s.shield_ui.pool = Some(PoolView { read_to: Some(26_628_545), waiting: 2, stake: None, held });
    s
}

/// The insert of what waits, proved on this computer.
pub fn inserting() -> State {
    let mut s = notes();
    (s.shield_ui.screen, s.shield_ui.from) = (SHIELD_REVIEW, SHIELD_HOME);
    s.shield_ui.waiting = Some(Waiting { op: shield_wire::OP_POOL_SPEND, since_ms: 0 });
    s.shield_ui.job.elapsed_s = 12;
    s.shield_ui.job.phase = Some(String::from("Proof"));
    s.shield_ui.job.permille = Some(300);
    s
}

/// The shield refused the last step.
pub fn refused() -> State {
    let mut s = notes();
    s.shield_ui.failure = Some("The shield did not open the pool account: no reason".into());
    s
}

/// Insert first while something waits, then the forms and a new reading;
/// none while a proof runs, and Insert not when nothing waits.
pub fn notes_presses() {
    let all =
        [Press::Footer(0), Press::Go(SHIELD_DEPOSIT), Press::Go(SHIELD_WITHDRAW), Press::Footer(1)];
    assert_eq!(presses(&notes()), [column(Side::Private), all.to_vec()].concat());
    assert_eq!(presses(&inserting()), column(Side::Private), "nothing while a proof runs");
    let mut s = notes();
    if let Some(v) = s.shield_ui.pool.as_mut() {
        v.held.iter_mut().for_each(|h| h.pending = 0)
    }
    assert!(!presses(&s).contains(&Press::Footer(0)), "nothing waits to be inserted");
    assert_eq!(presses(&refused())[column(Side::Private).len()], Press::Dismiss);
    let mut s = notes();
    click(&mut s, Press::Side(1));
    assert_eq!((s.side, s.view), (Side::Ethereum, VIEW_HOME), "no notes in public: Home");
    click(&mut s, Press::Side(0));
    click(&mut s, Press::Place(3));
    assert_eq!((s.view, s.shield_ui.screen), (VIEW_SHIELD, SHIELD_HOME), "Notes by the column");
}

/// The queue in plain words, singular and plural.
pub fn queue_words() {
    use wallet_screen_proofs::wallet::screen::side::notes_rows::queue;
    assert_eq!(queue(0), "No payment is waiting in the pool.");
    assert_eq!(queue(1), "1 payment is waiting in the pool.");
    assert_eq!(queue(2), "2 payments are waiting in the pool.");
}

/// A transfer of `kind` sent and its receipt in: `ok` or reverted.
fn landed(kind: Kind, ok: bool) -> State {
    let mut s = notes();
    s.shield_ui.flow.kind = kind;
    s.shield_ui.flow.calls = vec![CallHead { to: [0x70; 20], wei: 0, len: 4 }];
    s.shield_ui.flow.inserted = Some((0, 1));
    pool_flow::landed(&mut s, ok);
    s
}

/// An insert says what it did for this account, never more; a transfer
/// proved on the pool that reverts says nothing moved and offers to prove
/// it again in one press, which reads the pool and then proves the form.
pub fn landed_words() {
    use wallet_screen_proofs::wallet::shield::pool_again::*;
    assert_eq!(inserted_from("kind=insert\nmine=1\nleft=2\n"), Some((1, 2)));
    assert_eq!(inserted_from("kind=insert\n"), None, "an answer that does not say");
    assert_eq!(inserted_said(Some((0, 3))), INSERTED_OTHERS);
    assert_eq!(inserted_said(Some((2, 1))), INSERTED_PART);
    assert_eq!(inserted_said(Some((2, 0))), INSERTED_ALL);
    assert_eq!(inserted_said(None), INSERTED_UNTOLD);
    let s = landed(Kind::Insert, true);
    assert_eq!(s.shield_ui.news.as_deref(), Some(INSERTED_OTHERS), "none of its own went in");
    for (kind, form) in [(Kind::Send, SHIELD_SEND), (Kind::Withdraw, SHIELD_WITHDRAW)] {
        let mut s = landed(kind, false);
        assert_eq!(s.shield_ui.failure.as_deref(), Some(REVERTED_PROOF));
        assert_eq!(s.shield_ui.again, Some(form));
        if let Some(v) = s.shield_ui.pool.as_mut() {
            v.held.iter_mut().for_each(|h| h.pending = 0)
        }
        assert_eq!(s.shield_ui.screen, SHIELD_HOME);
        assert!(presses(&s).contains(&Press::Footer(0)), "Prove again, nothing waiting");
        click(&mut s, Press::Footer(0));
        assert_eq!(s.shield_ui.again, None, "Prove again was taken");
        let mut s = landed(kind, false);
        click(&mut s, Press::Dismiss);
        assert_eq!((s.shield_ui.failure.as_deref(), s.shield_ui.again), (None, None));
    }
    assert_eq!(landed(Kind::Insert, false).shield_ui.again, Some(SHIELD_REVIEW));
    let s = landed(Kind::Deposit, false);
    assert_eq!((s.shield_ui.failure.as_deref(), s.shield_ui.again), (Some(REVERTED), None));
    /* The reading for it ends in the proof of the same form. */
    let mut s = landed(Kind::Withdraw, false);
    s.shield_ui.again_reading = s.shield_ui.again.take();
    let body = "open=1\nchain=1\npool=0x7070707070707070707070707070707070707070\naddress=nox1a\n\
                read_to=9\nwaiting=0\nheld=0x0000000000000000000000000000000000000000|9|0|1||9";
    pool_open::read_done(&mut s, body);
    assert_eq!((s.shield_ui.again_reading, s.shield_ui.screen), (None, SHIELD_WITHDRAW));
    /* The form is asked again: here empty, so its own refusal. */
    use wallet_screen_proofs::wallet::shield::pool_units::NOT_AN_AMOUNT;
    assert_eq!(s.shield_ui.failure.as_deref(), Some(NOT_AN_AMOUNT));
}
