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

//! The presses that move money on the screens of the older frame: the
//! meter, Take back, an order's dispute and refund, a landed row. Each by
//! the click the window gets and by a hold: alone it does nothing, let go,
//! out of focus or over something changed it does nothing, held it acts.

use nonos_app_skeleton::{InputEvent, InputKind};
use nonos_nox_config::SEPOLIA_SHIELD;
use nonos_payment_proto::{Account, AccountRow, DeliveredMade, READY};
use wallet_screen_proofs::wallet::arm::look::Arm;
use wallet_screen_proofs::wallet::arm::on_show::on_show;
use wallet_screen_proofs::wallet::arm::rows::{ROW_CLAIM, ROW_CLOSE, ROW_TOPUP};
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::event::hold_sign::{begin_at, release, tick_at};
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::order::escrowing::Escrowing;
use wallet_screen_proofs::wallet::order::guard::poll::now;
use wallet_screen_proofs::wallet::order::send_step::{SendStep, DISPUTE};
use wallet_screen_proofs::wallet::order::terms::arming::{Guard, ARM_MS};
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::screen::shield::landed_move::ROW_MOVE;
use wallet_screen_proofs::wallet::send::hold::HOLD_MS;
use wallet_screen_proofs::wallet::shield::fresh_move::{Moving, Reviewed};
use wallet_screen_proofs::wallet::shield::landed_held::Held;
use wallet_screen_proofs::wallet::shield::probe::Shield;
use wallet_screen_proofs::wallet::state::shield_log::Kind;
use wallet_screen_proofs::wallet::state::shield_ui::{Spend, SHIELD_HOME, SHIELD_PROVING};
use wallet_screen_proofs::wallet::state::{State, VIEW_METER, VIEW_PURCHASE, VIEW_SHIELD};

use crate::side_states::{private_home, public_home};

/// High enough that no row is scrolled out of sight.
const HIGH: u32 = 2400;
const LANDED: [u8; 20] = [0x71; 20];

/// The presses only a build with the older pool offers.
const OF_THE_OLDER_POOL: [&str; 4] = ["claim", "take back", "landed approval", "landed deposits"];

struct Older {
    name: &'static str,
    make: fn() -> State,
    press: Press,
    change: fn(&mut State),
}

fn meter() -> State {
    let mut s = public_home();
    s.view = VIEW_METER;
    let row = AccountRow {
        channel_id: [1; 32],
        listing_id: [2; 32],
        chain_id: 11_155_111,
        deposit: 9,
        settled: 0,
        cumulative: 4,
        expiry: 0,
        frozen: false,
        reclaim_to: [3; 20],
    };
    let account = Account {
        flags: READY,
        address: [0x4D; 20],
        cap: 0,
        spent: 0,
        expiry: 0,
        left: 0,
        total: 1,
        rows: vec![row],
    };
    (s.meter.account, s.meter.asked, s.meter.picked) = (Some(account), true, Some(0));
    s.meter.cap_text = "100".into();
    s.meter.days_text = "30".into();
    s.meter.topup_text = "50".into();
    s
}

fn proving() -> State {
    let mut s = service(SHIELD_PROVING);
    s.shield_ui.spend = Some(Spend {
        id: Some("4".into()),
        kind: Kind::Send,
        asset: 0,
        amount: "0.25".into(),
        published: false,
        state: "kept, no lander took it".into(),
        minutes: 0,
        tx: None,
        self_settle: false,
        refusal: None,
        weakened: Vec::new(),
    });
    s
}

fn service(screen: u8) -> State {
    let mut s = private_home();
    (s.view, s.shield) = (VIEW_SHIELD, Shield::Present);
    (s.shield_ui.opened, s.shield_ui.screen) = (true, screen);
    s
}

fn landed(approval: bool) -> State {
    let mut s = service(SHIELD_HOME);
    s.meter.landed.scan.found.push((9, LANDED, Held { nox: 100, eth: 0 }));
    let review = Reviewed { id: 6, approval, pieces: 1, ..Reviewed::default() };
    s.meter.landed.moving =
        Some(Moving { address: LANDED, amount: 100, review: Some(review), ..Moving::default() });
    s
}

fn order(state: u8) -> State {
    let mut s = public_home();
    s.view = VIEW_PURCHASE;
    let mut p =
        crate::purchase::delivered(DeliveredMade::BadChunk { index: 1, calldata: vec![1; 40] });
    if let Some(w) = &mut p.watch.status {
        w.state = state;
    }
    s.meter.purchase = Some(p);
    s
}

fn failed() -> State {
    let mut s = order(2);
    let mut e = Escrowing::new(DISPUTE);
    e.step = SendStep::Failed("not sent");
    s.meter.purchase.as_mut().expect("an order").escrow = Some(e);
    s
}

fn elsewhere(s: &mut State) {
    s.meter.purchase.as_mut().expect("an order").refund_to[4] ^= 1;
}

fn more(s: &mut State) {
    s.meter.landed.scan.found[0].2.nox += 1;
}

fn all() -> Vec<Older> {
    let row = |n| Press::Row(n);
    let old = |name, make, press, change| Older { name, make, press, change };
    let mut all = vec![
        old("budget", meter, Press::Footer(1), |s| s.meter.cap_text.push('0')),
        old("top up", meter, row(ROW_TOPUP), |s| s.meter.topup_text.push('0')),
        old("close", meter, row(ROW_CLOSE), |s| s.meter.picked = None),
        old("claim", meter, row(ROW_CLAIM), |s| s.acct.address[3] ^= 1),
        old("take back", proving, Press::Footer(0), |s| {
            s.shield_ui.spend.as_mut().expect("a spend").amount.push('1')
        }),
        old("dispute", || order(2), Press::Footer(1), elsewhere),
        old("refund", || order(3), Press::Footer(1), elsewhere),
        old("try again", failed, Press::Footer(1), elsewhere),
        old("landed approval", || landed(true), row(ROW_MOVE), more),
        old("landed deposits", || landed(false), row(ROW_MOVE), more),
    ];
    all.retain(|o| SEPOLIA_SHIELD || !OF_THE_OLDER_POOL.contains(&o.name));
    all
}

/// Drawn and armed, on the network its screen belongs to.
fn up(o: &Older) -> State {
    let s = armed((o.make)());
    chain::pick(s.view == VIEW_SHIELD);
    s
}

/// `s` drawn with its presses armed.
fn armed(mut s: State) -> State {
    let since = Some(now().saturating_sub(ARM_MS));
    s.arm = Arm { shown: on_show(&s), guard: Guard { drawn: true, since } };
    crate::pins::draw(&s, HIGH, crate::sides::USUAL);
    s
}

/// Whether the armed meter takes a press on `row`.
pub fn meter_takes(row: u8) -> bool {
    armed(meter());
    (0..hits::count()).filter_map(hits::nth).any(|(p, _)| p == Press::Row(row))
}

/// What the press leaves behind: no service answers on this host, so what
/// was asked of one says so; a dispute or a refund stands as begun.
fn acted(s: &State) -> bool {
    let escrow = s.meter.purchase.as_ref().and_then(|p| p.escrow.as_ref());
    s.failure.is_some()
        || s.shield_ui.failure.is_some()
        || escrow.is_some_and(|e| e.step == SendStep::Reading)
}

fn click(s: &mut State, press: Press) {
    let mut at = (0..hits::count()).filter_map(hits::nth);
    let (_, r) = at.find(|(p, _)| *p == press).expect("a button");
    let e = InputEvent {
        kind: InputKind::ButtonDown,
        flags: 0,
        code: 0,
        x: (r.x + 4) as i32,
        y: (r.y + 4) as i32,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    on_event(s, e);
}

fn holds(o: &Older) {
    let (name, press, t) = (o.name, Some(o.press), now());
    let mut s = up(o);
    click(&mut s, o.press);
    assert!(!acted(&s) && s.holding.is_none(), "{name}: a click alone acts");
    assert!(s.status.starts_with(b"held back"), "{name}");
    begin_at(&mut s, press, true, t).expect("a held press");
    assert!(s.holding.is_some() && !acted(&s), "{name}: a press only begins it");
    tick_at(&mut s, true, t + HOLD_MS - 1);
    release(&mut s);
    assert!(!tick_at(&mut s, true, t + HOLD_MS) && !acted(&s), "{name}: let go");
    begin_at(&mut s, press, true, t);
    tick_at(&mut s, false, t + HOLD_MS);
    assert!(s.holding.is_none() && !acted(&s), "{name}: focus lost");
    begin_at(&mut s, press, true, t);
    (o.change)(&mut s);
    tick_at(&mut s, true, t + HOLD_MS);
    assert!(s.holding.is_none() && !acted(&s), "{name}: changed under the hold");
    let mut s = up(o);
    begin_at(&mut s, press, true, t);
    tick_at(&mut s, true, t + HOLD_MS);
    assert!(s.holding.is_none() && acted(&s), "{name}: held, it acts once");
}

pub fn older_presses_are_held() {
    for o in &all() {
        holds(o);
    }
    chain::pick(false);
}

/// While the disk takes no history, each of these whose transaction would
/// have had a row says so before it is pressed.
pub fn older_presses_say_they_are_not_listed() {
    use wallet_screen_proofs::wallet::send::sent::{Act, Payee};
    let moves = |o: &&Older| {
        ["dispute", "refund", "try again"].contains(&o.name) || o.name.starts_with("landed")
    };
    let all = all();
    for o in all.iter().filter(moves) {
        let draw = |s: &State| {
            crate::pins::draw(s, HIGH, crate::sides::USUAL);
            crate::pins::draw(s, HIGH, crate::sides::USUAL).px
        };
        let mut s = up(o);
        chain::pick(s.view == VIEW_SHIELD);
        let was = draw(&s);
        s.history.told = Some((Act::Pay, 0, 1, Payee::Account([1; 20])));
        assert!(was != draw(&s), "{}: not said", o.name);
        assert!((0..hits::count()).filter_map(hits::nth).any(|(p, _)| p == o.press), "{}", o.name);
        /* A landed row that stopped is not under review: nothing is signed. */
        if let Some(m) = &mut s.meter.landed.moving {
            m.stopped = Some("not sent".into());
            let said = draw(&s);
            s.history.told = None;
            assert!(said == draw(&s), "{}: said beside a stopped move", o.name);
        }
    }
    chain::pick(false);
}
