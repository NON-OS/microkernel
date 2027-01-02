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

//! The keys the wallet's row presses in the booted image, played here on
//! the wallet's own screens in the half window it opens in there. The row
//! counts Tabs blind, so each case is held to the press its Enter falls on;
//! what a key asks of a service the host has not is set before the next.

use nonos_app_skeleton::PaintBuffer;
use nonos_app_skeleton::{KEY_BACKSPACE, KEY_ENTER, KEY_ESC, KEY_F6, KEY_LEFT};
use nonos_app_skeleton::{KEY_PAGE_DOWN, KEY_TAB};
use wallet_screen_proofs::wallet::accounts::scan_run::Phase;
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::screen::hits::{
    self,
    Press::{self, *},
};
use wallet_screen_proofs::wallet::send::{STAGE_FORM, STAGE_SENT};
use wallet_screen_proofs::wallet::state::shield_ui::{SHIELD_DEPOSIT, SHIELD_WITHDRAW};
use wallet_screen_proofs::wallet::state::side::Side::{self, Ethereum, Private};
use wallet_screen_proofs::wallet::state::*;

use crate::half::half_content;
use crate::{backup_states, notes_states, private_states, remove_states, restore_states};
use crate::{send_states, settings_states, side_states};

const KEYS: &str = include_str!("../../../../tools/wallet_e2e/row_keys.txt");
/// A thousandth of an ETH or a NOX.
const MILLI: u128 = 1_000_000_000_000_000;
/// The accounts the pool pays out to.
const THIRD: &str = "0xd285e1e76bb592ec8141b631d73e8613ef24aa35";
const FOURTH: &str = "0x1da694522d3bc6e2567e5f720065c7d3c5c7659d";
/// The keys that leave the wallet for the Terminal and come back.
const AWAY: [&str; 2] = ["key:ctrl+alt+t", "wait:10"];

struct Walk {
    steps: std::vec::IntoIter<&'static str>,
    s: State,
    /// What each Enter fell on: a press, or None for the screen itself.
    pressed: Vec<Option<Press>>,
}

fn case(name: &str) -> Walk {
    let from = KEYS.split("# ").find_map(|c| c.strip_prefix(name)?.strip_prefix('\n'));
    let steps: Vec<_> = from.expect("the row has the case").lines().collect();
    Walk { steps: steps.into_iter(), s: side_states::welcome(), pressed: Vec::new() }
}

impl Walk {
    fn on(&mut self, s: State) -> &mut Self {
        self.s = s;
        self
    }

    fn draw(&self) {
        let (w, h) = half_content(1920, 1080);
        let mut px = vec![0u32; (w * h) as usize];
        paint(&self.s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    }

    fn key(&mut self, code: u32) {
        self.draw();
        if code == KEY_ENTER {
            self.pressed.push(self.s.focus.selected);
        }
        crate::input::sent(&mut self.s, code);
    }

    /// Every step to the next `last`, that one too; the presses its Enters
    /// fell on since the last call.
    fn to(&mut self, last: &str) -> Vec<Option<Press>> {
        loop {
            let step = self.steps.next().unwrap_or_else(|| panic!("no more {last}"));
            match step.split_once(':') {
                Some(("type", text)) => text.bytes().for_each(|b| self.key(u32::from(b))),
                Some(("hold", _)) => self.key(KEY_ENTER),
                Some(("key", name)) => self.key(code(name)),
                _ => {}
            }
            if step == last {
                return std::mem::take(&mut self.pressed);
            }
        }
    }

    /// The steps to the next `last` without a key sent.
    fn skip(&mut self, last: &str) {
        assert!(self.steps.any(|s| s == last), "no more {last}");
    }

    fn at(&self) -> (u8, Side) {
        (self.s.view, self.s.side)
    }
}

fn code(name: &str) -> u32 {
    match name {
        "tab" => KEY_TAB,
        "left" => KEY_LEFT,
        "ret" => KEY_ENTER,
        "esc" => KEY_ESC,
        "f6" => KEY_F6,
        "pgdn" => KEY_PAGE_DOWN,
        "backspace" => KEY_BACKSPACE,
        "r" => u32::from(b'r'),
        other => panic!("{other} is no key of the wallet"),
    }
}

/// Settings of a wallet whose words the keyring holds.
fn settings() -> State {
    let mut s = settings_states::settings();
    s.acct.words = WORDS_HELD;
    s
}

fn dev_chain(w: &mut Walk) {
    let pressed = w.to("key:r");
    assert_eq!(pressed, [Side(0), Place(5), Network(2), Place(0)].map(Some));
    assert_eq!(w.at(), (VIEW_HOME, Private), "the account is read on Home");
}

/// From any screen to the hold that removes the wallet.
fn remove(w: &mut Walk) {
    w.on(settings());
    assert_eq!(w.to("wait:2"), [Some(Place(5))]);
    assert_eq!(w.to("key:ret"), [Some(Row(8))]);
    assert_eq!(w.s.view, VIEW_REMOVE);
    w.on(remove_states::asking());
    assert_eq!(w.to("wait:150"), [Some(Footer(2)), None]);
    use wallet_screen_proofs::wallet::arm::{moves::moves, on_show::on_show};
    w.on(remove_states::unread());
    let shown = on_show(&w.s).expect("its button waits to be held");
    assert!(!moves(shown, None), "Enter alone holds nothing here");
    assert_eq!(w.to("hold:ret:2500"), [Some(Footer(0))]);
    assert!(hits::placed(Footer(1)), "Keep it works with the notice scrolled away");
    let after_one = w.steps.clone();
    w.on(remove_states::unread());
    assert_eq!(w.to("hold:ret:2500"), [Some(Footer(0))]);
    /* The wallet gone by the first hold: the second falls on the first
     * screen and makes nothing there, and Esc comes back to it. */
    let mut gone = Walk { steps: after_one, s: side_states::welcome(), pressed: Vec::new() };
    gone.to("key:esc");
    assert!(gone.s.view == side_states::welcome().view && gone.s.vault.making.is_none());
    w.to("key:esc");
}

/// Every case, called from the one test of views.rs, which holds the scale.
pub fn the_row_presses_what_it_means_to() {
    created();
    saved();
    from_the_file();
    from_the_words();
    received();
    paid();
    pool();
    after_a_restart();
}

fn created() {
    let mut w = case("create a wallet, 24 words with the LONEWOLF tag");
    assert_eq!(w.to("wait:75"), [Some(Footer(0))]);
    w.on(settings_states::settings());
    w.skip("wait:5");
    dev_chain(&mut w);
}

fn saved() {
    let mut w = case("save an encrypted backup of the words");
    w.on(settings());
    assert_eq!(w.to("wait:2"), [Some(Place(5))]);
    assert_eq!(w.to("key:ret"), [Some(Row(6))]);
    assert_eq!(w.s.view, VIEW_BACKUP);
    w.on(backup_states::form());
    assert_eq!(w.to("wait:150"), [Some(Field(1)), None]);
    let form = &w.s.backup;
    assert_eq!((form.password.as_str(), form.again.as_str()), ("walletrow123", "walletrow123"));
}

fn from_the_file() {
    let mut w = case("wipe, then restore from the backup file");
    remove(&mut w);
    w.on(side_states::welcome());
    assert_eq!(w.to("key:ret"), [Some(Footer(3))]);
    w.on(restore_states::pick());
    assert_eq!(w.to("key:ret"), [Some(Row(0))]);
    w.on(restore_states::password());
    w.s.restore.password.clear();
    w.to("type:walletrow123");
    assert_eq!(w.s.restore.password, "walletrow123");
    assert_eq!(w.to("wait:150"), [None]);
    w.on(restore_states::confirm());
    assert_eq!(w.to("wait:10"), [Some(Footer(0))]);
    dev_chain(w.on(side_states::private_home()));
}

fn from_the_words() {
    let mut w = case("restore from the words, same addresses on both sides");
    remove(&mut w);
    w.on(side_states::welcome());
    assert_eq!(w.to("key:ret"), [Some(Footer(2))]);
    assert_eq!(w.s.view, VIEW_RECOVER);
    assert_eq!(w.to("wait:15"), [None]);
    dev_chain(w.on(side_states::private_home()));
    /* The look for further accounts, on the dev chain, reads the settle
     * account: a restore's own look was made on another network. */
    assert_eq!(w.to("wait:3"), [Some(Side(1))]);
    assert_eq!(w.at(), (VIEW_HOME, Ethereum));
    assert_eq!(w.to("wait:5"), [Some(Accounts)]);
    assert_eq!(w.s.view, VIEW_ACCOUNTS);
    let mut w = case("the look goes on");
    w.on(crate::scan_states::unread());
    assert_eq!(w.to("wait:3"), [Some(Footer(1))]);
    let scan = w.s.acct.scan.as_ref().expect("a look");
    assert_eq!(scan.phase, Phase::Running, "a look that could not read is asked again");
}

fn received() {
    let mut w = case("receive on both sides");
    /* The case before leaves the wallet on the Ethereum side. */
    w.on(side_states::public_home());
    assert_eq!(w.to("wait:3"), [Some(Side(0))]);
    assert_eq!(w.to("wait:60"), [Some(Place(1))]);
    assert_eq!(w.at(), (VIEW_RECEIVE, Private));
    assert_eq!(w.to("wait:3"), [None], "Enter copies");
    w.skip(AWAY[0]);
    w.skip(AWAY[1]);
    assert_eq!(w.to("wait:5"), [Some(Side(1))]);
    assert_eq!(w.at(), (VIEW_RECEIVE, Ethereum));
}

/// One payment of `case` on the form to its review, from wherever the last
/// left the wallet, and what the form then holds.
fn payment(w: &mut Walk, token: u8, units: u128) {
    assert_eq!(w.to("wait:3").last(), Some(&Some(Place(2))));
    assert_eq!(w.at(), (VIEW_SEND, Ethereum));
    assert_eq!(w.to("wait:2"), [Some(Asset(token))]);
    let pressed = w.to("wait:30");
    assert_eq!(pressed, [Some(Field(0)), None]);
    let (send, places) = (&w.s.send, if token == 2 { 6 } else { 18 });
    assert_eq!(&send.to_hex[..send.to_len], b"70997970c51812dc3a010c7d01b50e0d17dc79c8");
    assert_eq!((send.token, send.amount.scaled(places)), (token, units));
}

fn sent(w: &mut Walk) {
    let form = std::mem::replace(&mut w.s, send_states::review());
    assert_eq!(w.to("hold:ret:2500"), [None]);
    w.s = form;
    (w.s.send.stage, w.s.send.draft, w.s.action) = (STAGE_SENT, None, None);
    w.s.send.amount.clear();
}

fn paid() {
    let mut w = case("send ETH, NOX and USDC");
    w.on(side_states::public_home());
    assert_eq!(w.to("key:r"), [Some(Place(0))]);
    for (token, units) in [(0, MILLI * 10), (1, MILLI * 1000), (2, 1_000_000)] {
        payment(&mut w, token, units);
        sent(&mut w);
    }
    /* A payment that did not go leaves its amount in the form. */
    let mut form = w.s;
    form.send.stage = STAGE_FORM;
    [0, 0, 7].into_iter().for_each(|d| form.send.amount.digit(d, 18));
    let mut w = case("node down");
    w.on(form);
    payment(&mut w, 0, MILLI);
    let mut w = case("stuck payment and its replacement");
    w.on(side_states::public_home());
    payment(&mut w, 0, MILLI);
    sent(&mut w);
    payment(&mut w, 0, MILLI);
}

/// Notes with nothing waiting in the queue.
fn notes() -> State {
    let mut s = notes_states::notes();
    s.shield_ui.pool.iter_mut().flat_map(|p| &mut p.held).for_each(|h| h.pending = 0);
    s
}

fn pool() {
    let mut w = case("deposit into the pool");
    w.on(side_states::public_home());
    assert_eq!(w.to("wait:5"), [Some(Place(0)), Some(Side(0))]);
    assert_eq!(w.to("wait:3"), [Some(Place(3))]);
    w.on(notes());
    assert_eq!(w.to("wait:3"), [Some(Footer(1))], "the pool is read again");
    w.on(notes());
    assert_eq!(w.to("wait:3"), [Some(Go(SHIELD_DEPOSIT))]);
    w.s.shield_ui.amount = "0.25".into();
    w.to("type:0.005");
    assert_eq!((w.s.shield_ui.amount.as_str(), w.s.shield_ui.screen), ("0.005", SHIELD_DEPOSIT));
    assert_eq!(w.to("key:ret"), [None]);
    w.on(private_states::review());
    assert_eq!(w.to("hold:ret:2500"), [None]);
    w.on(notes_states::notes());
    assert_eq!(w.to("wait:3"), [Some(Place(3))]);
    w.on(notes_states::notes());
    assert_eq!(w.to("wait:3"), [Some(Footer(0))], "what waits is inserted");
    private_send();
    spend(&mut case("withdraw"), Go(SHIELD_WITHDRAW), THIRD, "0.003");
    received_again();
}

/// From the press that opens one of the pool's forms to its hold.
fn spend(w: &mut Walk, opens: Press, to: &str, amount: &str) {
    w.on(notes());
    assert_eq!(w.to("wait:3"), [Some(Place(3))]);
    w.on(notes());
    assert_eq!(w.to("wait:3"), [Some(Footer(1))]);
    w.on(notes());
    w.s.shield_ui.amount = "0.005".into();
    assert_eq!(w.to("wait:3"), [Some(opens)]);
    let typed = w.to("row:mark");
    assert!(typed.is_empty());
    let ui = &w.s.shield_ui;
    assert_eq!((ui.to.as_str(), ui.amount.as_str()), (to, amount));
    assert_eq!(w.to("key:ret"), [None]);
    w.on(private_states::review());
    assert_eq!(w.to("hold:ret:2500"), [None]);
}

/// Send of the sidebar on the Private side is the pool's form, and a nox1
/// address typed whole is the one the form then holds.
fn private_send() {
    let second = include_str!("../../../wallet_proofs/fixtures/nox1-second-phrase.txt").trim();
    let mut w = case("private send to a second wallet, from the settle account");
    spend(&mut w, Place(2), second, "0.002");
    assert!(w.steps.any(|s| s == "key:ret"), "and its Notes after");
}

/// The first wallet removed by its words, which no backup here holds, and the
/// second opened from its own.
fn received_again() {
    let mut w = case("the second wallet receives it");
    w.on(side_states::public_home());
    assert_eq!(w.to("wait:3"), [Some(Side(0))]);
    w.on(settings());
    assert_eq!(w.to("wait:2"), [Some(Place(5))]);
    assert_eq!(w.to("wait:3"), [Some(Row(8))]);
    assert_eq!(w.s.view, VIEW_REMOVE);
    w.on(remove_states::settled());
    w.to(
        "type:vast danger castle sample yellow fog brisk salad leisure dragon orchard ticket all \
          pause blind plate timber silent annual cycle write dolphin skirt border",
    );
    assert!(w.s.remove.typed.starts_with("vast danger") && w.s.remove.typed.ends_with("border"));
    assert_eq!(w.to("wait:10"), [None], "Enter checks the words typed");
    for _ in 0..2 {
        w.on(remove_states::unread());
        assert_eq!(w.to("hold:ret:2500"), [Some(Footer(0))]);
    }
    w.to("row:mark");
    w.to("row:mark");
    w.on(side_states::welcome());
    assert_eq!(w.to("key:ret"), [Some(Footer(2))]);
    assert_eq!(w.s.view, VIEW_RECOVER);
    assert_eq!(w.to("wait:15"), [None]);
    dev_chain(w.on(side_states::private_home()));
    spend(&mut w, Go(SHIELD_WITHDRAW), FOURTH, "0.002");
}

fn after_a_restart() {
    let mut w = case("Activity on both sides after a restart");
    w.skip("row:mark");
    dev_chain(w.on(side_states::private_home()));
    assert_eq!(w.to("wait:10"), [Some(Place(4))]);
    assert_eq!(w.at(), (VIEW_ACTIVITY, Private));
    assert_eq!(w.to("wait:10"), [Some(Side(1))]);
    assert_eq!(w.at(), (VIEW_ACTIVITY, Ethereum));
}
