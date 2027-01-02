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

//! Removing a finished wallet: refused for each thing that is unsettled,
//! asked twice for what could not be checked, done only by a hold after
//! the words, the key or the password; and what goes, in what order, over
//! a store and a keyring that fail one step at a time.

use nonos_app_skeleton::KEY_ESC;
use nonos_payment_proto::{Account, AccountRow, DeliveredMade, READY};
use wallet_screen_proofs::wallet::arm::look::Arm;
use wallet_screen_proofs::wallet::arm::on_show::on_show;
use wallet_screen_proofs::wallet::backup::Step;
use wallet_screen_proofs::wallet::event::hold_sign::{begin_at, release, tick_at};
use wallet_screen_proofs::wallet::history::book::Amiss;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::order::terms::arming::{Guard, ARM_MS};
use wallet_screen_proofs::wallet::remove::act::{allowed, gone, AGAIN, STAYED};
use wallet_screen_proofs::wallet::remove::press::tick;
use wallet_screen_proofs::wallet::remove::prove::{key as key_of, phrase};
use wallet_screen_proofs::wallet::remove::unsettled::*;
use wallet_screen_proofs::wallet::remove::wipe::{wipe, Left, Places};
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::settings::words::{offered, METER};
use wallet_screen_proofs::wallet::send::hold::HOLD_MS;
use wallet_screen_proofs::wallet::send::sent::{Fate, Word};
use wallet_screen_proofs::wallet::shield::due::Why;
use wallet_screen_proofs::wallet::shield::pool_owed::{Kept, Owed};
use wallet_screen_proofs::wallet::shield::pool_view::{Holding, PoolView};
use wallet_screen_proofs::wallet::state::shield_log::Kind;
use wallet_screen_proofs::wallet::state::shield_ui::{Held, Spend, Waiting};
use wallet_screen_proofs::wallet::state::{
    State, VIEW_BACKUP, VIEW_HOME, VIEW_REMOVE, VIEW_SETTINGS, WORDS_HELD, WORDS_NONE,
};

use crate::side_keys::{click, key, presses};
use crate::side_states::{opened, routed};

const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
    abandon abandon about";

/// Nothing under way, and everything read.
pub fn settled() -> State {
    let mut s = routed(opened(VIEW_REMOVE));
    s.acct.words = WORDS_HELD;
    s.broadcast.sent.list.clear();
    s.shield_ui.pool =
        Some(PoolView { read_to: Some(26_700_000), waiting: 0, stake: None, held: Vec::new() });
    s.shield_ui.owed.read = Some(Owed::default());
    s.meter.account = Some(Account {
        flags: READY,
        address: [0x4D; 20],
        cap: 0,
        spent: 0,
        expiry: 0,
        left: 0,
        total: 0,
        rows: Vec::new(),
    });
    s.history.open = true;
    s
}

pub fn asking() -> State {
    let mut s = settled();
    "abandon abandon abandon".chars().for_each(|c| key(&mut s, c.into()));
    s
}

pub fn proved() -> State {
    let mut s = settled();
    s.remove.proved = true;
    s
}

pub fn unsettled() -> State {
    let mut s = settled();
    sending(&mut s);
    channel(&mut s);
    notes(&mut s);
    s
}

pub fn unread() -> State {
    let mut s = proved();
    s.shield_ui.owed.read = None;
    s
}

fn kept(s: &mut State, to: [u8; 20]) {
    let one = Kept { to, asset: [0; 20], amount: 1 };
    s.shield_ui.owed.read.get_or_insert_default().list.push(one);
}

fn sending(s: &mut State) {
    let mut sent = crate::activity_states::a_send();
    (sent.fate, sent.word) = (Fate::Waiting, Word::Unknown);
    s.broadcast.sent.list.push(sent);
}

fn meter(s: &mut State) -> &mut Account {
    s.meter.account.as_mut().expect("a meter")
}

fn channel(s: &mut State) {
    let row = AccountRow {
        channel_id: [1; 32],
        listing_id: [2; 32],
        chain_id: 1,
        deposit: 9,
        settled: 4,
        cumulative: 4,
        expiry: 0,
        frozen: false,
        reclaim_to: [3; 20],
    };
    (meter(s).rows, meter(s).total) = (vec![row], 1);
}

fn notes(s: &mut State) {
    let one = Holding { asset: [0; 20], spendable: 1, pending: 0, notes: 1, unit: Some(1), one: 1 };
    s.shield_ui.pool.as_mut().expect("a pool").held.push(one);
}

fn order(s: &mut State, state: u8, pending: u128) {
    let mut p = crate::purchase::delivered(DeliveredMade::Ok { content_len: 9 });
    let w = p.watch.status.as_mut().expect("a status");
    (w.state, w.pending, w.extra) = (state, pending, 0);
    s.meter.purchase = Some(p);
}

fn spend(tx: Option<&str>) -> Spend {
    Spend {
        id: None,
        kind: Kind::Send,
        asset: 0,
        amount: "1".into(),
        published: true,
        state: String::new(),
        minutes: 0,
        tx: tx.map(String::from),
        self_settle: false,
        refusal: None,
        weakened: Vec::new(),
    }
}

/// What is said, and what brings the wallet to say it.
type Case = (&'static str, fn(&mut State));

/// Each thing that is under way, by itself, and what is said of it.
fn refusals() -> Vec<Case> {
    vec![
        (SENDING, sending),
        (SENDING, |s| {
            sending(s);
            s.broadcast.sent.list[0].fate = Fate::InBlock { block: 1, ok: true };
        }),
        (WORKING, |s| s.shield_ui.waiting = Some(Waiting { op: 4, since_ms: 0 })),
        (WORKING, |s| s.backup.step = Step::Making),
        (ORDER, |s| order(s, 0, 0)),
        (ORDER, |s| order(s, 1, 0)),
        (ORDER, |s| order(s, 2, 0)),
        (ORDER, |s| order(s, 5, 1)),
        (DISPUTE, |s| order(s, 3, 0)),
        (REFUND, |s| s.meter.landed.due.add([7; 20], Why::RefundSent, 0)),
        (BUDGET, |s| (meter(s).left, meter(s).expiry) = (1, u64::MAX)),
        (CHANNEL, channel),
        (NOTES, notes),
        (NOTES, |s| {
            notes(s);
            let h = &mut s.shield_ui.pool.as_mut().expect("a pool").held[0];
            (h.spendable, h.pending) = (0, 1);
        }),
        (NOTES, |s| {
            s.shield_ui.held[1] = Some(Held { spendable: "0".into(), pending: "0.05".into() })
        }),
        (SPEND, |s| s.shield_ui.spend = Some(spend(None))),
        (SPEND, |s| s.shield_ui.earlier.push(spend(None))),
        (PAYOUT, |s| kept(s, s.acct.address)),
        (PAYOUT, |s| {
            s.acct.list.push(crate::scan_states::account(20));
            kept(s, s.acct.list.last().expect("an account").address);
        }),
        (PAYOUT, |s| {
            s.acct.settle = Some(crate::scan_states::account(21));
            kept(s, s.acct.settle.expect("the settle account").address);
        }),
    ]
}

/// Each is said, takes the field and the hold away, and refuses even a
/// removal that was already proved.
fn each_refusal() {
    for (i, (why, make)) in refusals().into_iter().enumerate() {
        let mut s = settled();
        make(&mut s);
        assert_eq!(standing(&s, 1_000).open, [why], "case {i}");
        assert_eq!(on_foot(&s), [Press::Footer(1)], "{why}");
        key(&mut s, b'a'.into());
        assert!(s.remove.typed.is_empty(), "{why}");
        let mut s = proved();
        make(&mut s);
        assert!(on_show(&s).is_none() && !allowed(&mut s), "{why}");
        assert_eq!(on_foot(&s), [Press::Footer(1)], "{why}");
    }
}

fn on_foot(s: &State) -> Vec<Press> {
    presses(s).into_iter().filter(|p| matches!(p, Press::Footer(_))).collect()
}

/// What has ended does not stand in the way.
fn settled_things() {
    let ended: [fn(&mut State); 7] = [
        |s| {
            sending(s);
            s.broadcast.sent.list[0].fate = Fate::Confirmed { ok: true };
        },
        |s| {
            sending(s);
            s.broadcast.sent.list[0].fate = Fate::Dropped;
        },
        |s| order(s, 4, 0),
        |s| order(s, 5, 0),
        |s| {
            channel(s);
            meter(s).rows[0].deposit = 4;
        },
        |s| (meter(s).left, meter(s).expiry) = (1, 999),
        |s| s.shield_ui.spend = Some(spend(Some("0xaa"))),
    ];
    for (i, make) in ended.iter().enumerate() {
        let mut s = settled();
        make(&mut s);
        assert_eq!(standing(&s, 1_000), Standing::default(), "case {i}");
    }
}

/// What was not read is named, and goes only with a second hold over the
/// same list.
fn not_checked() {
    let cases: [Case; 7] = [
        (NO_OWED, |s| s.shield_ui.owed.read = None),
        (OTHERS, |s| kept(s, [0x77; 20])),
        (NO_METER, |s| meter(s).total = 1),
        (NO_POOL, |s| s.shield_ui.pool = None),
        (NO_POOL, |s| s.shield_ui.pool.as_mut().expect("a pool").read_to = None),
        (NO_HISTORY, |s| (s.vault.saved, s.history.open) = (true, false)),
        (NO_HISTORY, |s| (s.vault.saved, s.history.amiss) = (true, Some(Amiss::Broken))),
    ];
    for (i, (why, make)) in cases.into_iter().enumerate() {
        let mut s = proved();
        make(&mut s);
        assert_eq!(standing(&s, 1_000).unread, [why], "case {i}");
        assert!(!allowed(&mut s) && s.remove.said == Some(AGAIN), "{why}");
        assert!(allowed(&mut s), "{why}: a second hold");
        /* One thing more that is not known is asked about again. */
        s.acct.owed = Some(wallet_screen_proofs::wallet::accounts::listed(&s));
        assert!(!allowed(&mut s), "{why}");
    }
    /* A list cut short is not the whole of it. */
    let mut s = proved();
    s.shield_ui.owed.read = Some(Owed { list: Vec::new(), more: 1 });
    assert_eq!(standing(&s, 1_000).unread, [NO_OWED]);
    /* A silent meter matters only where one has something to pay. */
    let mut s = proved();
    s.meter.account = None;
    assert_eq!(standing(&s, 1_000).unread.contains(&NO_METER), offered(METER));
    let mut s = proved();
    (s.shield_ui.pool, s.acct.words) = (None, WORDS_NONE);
    s.shield_ui.owed.read = None;
    assert_eq!(standing(&s, 1_000).unread, [""; 0], "a key has no pool account");
}

/// Nothing goes before the proof, and nothing typed outlives the screen.
fn the_proof() {
    let mut s = asking();
    assert_eq!(s.remove.typed, "abandon abandon abandon");
    assert!(on_show(&s).is_none() && !allowed(&mut s));
    click(&mut s, Press::Footer(0));
    assert!(!s.remove.proved && s.remove.typed.is_empty() && s.remove.said.is_some());
    let mut s = asking();
    key(&mut s, KEY_ESC);
    assert!(s.view == VIEW_SETTINGS && s.remove.typed.is_empty());
    for leave in [(|s: &mut State| s.view = VIEW_HOME) as fn(&mut State), |s| {
        wallet_screen_proofs::wallet::event::lock(s);
    }] {
        let mut s = asking();
        s.remove.proved = true;
        leave(&mut s);
        tick(&mut s);
        assert!(!s.remove.proved && s.remove.typed.is_empty(), "left behind");
    }
    let (n, held) = phrase(WORDS.as_bytes()).expect("a phrase");
    assert_eq!((n, held[0], held[11], held[12]), (12, 0, 3, 0));
    for bad in ["", "abandon", "abandon zzz", &[WORDS, " about"].concat(), &"about ".repeat(25)] {
        assert!(phrase(bad.as_bytes()).is_err(), "{bad}");
    }
    let hex = "0x".to_string() + &"0f".repeat(32);
    assert_eq!(*key_of(hex.as_bytes()).expect("a key"), [15; 32]);
    assert_eq!(*key_of(&hex.as_bytes()[2..]).expect("a key"), [15; 32]);
    assert!(key_of(&hex.as_bytes()[..65]).is_err() && key_of("xy".repeat(32).as_bytes()).is_err());
}

/// The backup's password: only a file that opened with this wallet's words
/// is the proof, and leaving comes back to the removal.
fn the_password() {
    let mut s = settled();
    click(&mut s, Press::Footer(2));
    assert!(s.view == VIEW_BACKUP && s.backup.step == Step::Retype);
    for step in [Step::Reopening, Step::Retype, Step::Saved] {
        s.backup.step = step;
        assert!(!tick(&mut s) && !s.remove.proved);
    }
    s.backup.step = Step::Opens;
    assert!(tick(&mut s) && s.remove.proved && s.view == VIEW_REMOVE);
    let mut s = settled();
    click(&mut s, Press::Footer(2));
    key(&mut s, KEY_ESC);
    tick(&mut s);
    assert!(s.view == VIEW_REMOVE && !s.remove.proved && !s.remove.checking);
    /* A check nobody asked for here proves nothing here. */
    let mut s = crate::backup_states::opens();
    tick(&mut s);
    assert!(!s.remove.proved);
    /* A wallet from a key has no file to open. */
    let mut s = settled();
    s.acct.words = WORDS_NONE;
    assert_eq!(on_foot(&s), [Press::Footer(1)]);
}

/// Only the whole hold removes it. No store answers on this host, so what
/// was kept on the disk stays, and that is said.
fn the_hold() {
    let armed = |make: fn() -> State| {
        let mut s = make();
        (s.vault.saved, s.acct.list) = (true, Vec::new());
        let since = Some(now().saturating_sub(ARM_MS));
        s.arm = Arm { shown: on_show(&s), guard: Guard { drawn: true, since } };
        presses(&s);
        s
    };
    let (press, t) = (Some(Press::Footer(0)), now());
    let mut s = armed(proved);
    click(&mut s, Press::Footer(0));
    release(&mut s);
    assert!(s.remove.said.is_none(), "a click");
    begin_at(&mut s, press, true, t);
    tick_at(&mut s, true, t + HOLD_MS - 1);
    assert!(s.holding.is_some() && s.remove.said.is_none(), "not held long enough");
    sending(&mut s);
    tick_at(&mut s, true, t + HOLD_MS);
    assert!(s.holding.is_none() && s.remove.said.is_none(), "a payment left meanwhile");
    let mut s = armed(proved);
    begin_at(&mut s, press, true, t);
    tick_at(&mut s, true, t + HOLD_MS);
    assert_eq!(s.remove.said, Some(STAYED));
    assert!(s.acct.address_ready && s.vault.saved, "still here");
}

#[derive(Default)]
struct Fake {
    did: Vec<String>,
    fails: &'static str,
}

impl Fake {
    fn at(&mut self, name: String) -> bool {
        self.did.push(name.clone());
        name != self.fails
    }
}

impl Places for Fake {
    fn vault(&mut self) -> bool {
        self.at("vault".into())
    }
    fn words(&mut self) -> bool {
        self.at("words".into())
    }
    fn history(&mut self) -> bool {
        self.at("history".into())
    }
    fn staging(&mut self) -> bool {
        self.at("staging".into())
    }
    fn accounts(&mut self) -> bool {
        self.at("accounts".into())
    }
    fn key(&mut self, id: u32) -> bool {
        self.at(format!("key {id}"))
    }
}

fn what_goes() {
    let disk = ["vault", "words", "history", "staging", "accounts"];
    let all = [&disk[..], &["key 6", "key 5", "key 4"]].concat();
    let run = |fails, on_disk| {
        let mut f = Fake { fails, ..Fake::default() };
        let left = wipe(&mut f, &[4, 5, 6], on_disk);
        (left, f.did)
    };
    assert_eq!(run("", true), (Some(Left::default()), all.iter().map(|s| s.to_string()).collect()));
    assert_eq!(run("vault", true), (None, vec!["vault".to_string()]), "nothing else is touched");
    for name in &disk[1..] {
        let (left, did) = run(name, true);
        assert_eq!(left, Some(Left { disk: true, keys: false }), "{name}");
        assert_eq!(did.len(), all.len(), "{name}: the rest still goes");
    }
    assert_eq!(run("key 5", true).0, Some(Left { disk: false, keys: true }));
    /* In memory beside another wallet's records: those are not touched. */
    assert_eq!(run("", false).1, ["key 6", "key 5", "key 4"]);
}

/// The window afterwards holds nothing of the wallet.
fn afterwards() {
    let mut s = unsettled();
    (s.vault.keyring_port, s.vault.owner_pid, s.vault.wallet_id) = (7, 8, 9);
    s.history.mark = 3;
    s.custody.recover_len = 4;
    gone(&mut s, &Left::default());
    let v = &s.vault;
    assert_eq!((v.keyring_port, v.owner_pid, v.wallet_id), (7, 8, 0));
    assert!(v.restore_tried && !v.saved && !s.acct.address_ready && s.acct.list.is_empty());
    assert!(s.broadcast.sent.list.is_empty() && s.meter.account.is_none());
    assert!(s.shield_ui.pool.is_none() && s.custody.recover_len == 0 && s.view == VIEW_HOME);
    assert!(!s.remove.proved && s.acct.address == [0; 20]);
}

pub fn remove_rules() {
    each_refusal();
    settled_things();
    not_checked();
    the_proof();
    the_password();
    the_hold();
    what_goes();
    afterwards();
}
