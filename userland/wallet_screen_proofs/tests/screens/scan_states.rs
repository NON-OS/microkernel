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

//! The look for further accounts as the person sees it: how far it came, a
//! stop and going on, a read that does not come, an account the list has no
//! room for, and what is said when none was used. No keyring answers on this
//! host, so the addresses asked about are put in by hand.

use wallet_screen_proofs::wallet::accounts::scan_run::{job, took, Phase, Scan};
use wallet_screen_proofs::wallet::accounts::{press_scan, scan_said, Account};
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::{State, VIEW_ACCOUNTS, WORDS_HELD};

use crate::side_states::{opened, routed};

const MAINNET: u64 = 1;

/// The Accounts screen of a restored wallet, its look just begun.
fn begun() -> State {
    let mut s = routed(opened(VIEW_ACCOUNTS));
    s.acct.words = WORDS_HELD;
    /* The chain counts nothing sent. */
    (s.reads.nonce_ready, s.reads.live_nonce) = (true, 0);
    (s.net.link.rpc_chain_ok, s.acct.list) = (true, vec![account(0)]);
    s.acct.scan = Some(Scan::new(MAINNET));
    s
}

pub fn account(index: u8) -> Account {
    Account { index, id: index.into(), address: [0x50 + index; 20], branched: index > 0 }
}

/// The next read asked, and its addresses.
fn ask(s: &mut State) -> Vec<[u8; 20]> {
    let scan = s.acct.scan.as_mut().expect("a look");
    let look = scan.walk.next().expect("more to look at");
    let all: Vec<_> = look.paths().map(|(i, b)| [i | u8::from(b) << 7; 20]).collect();
    scan.asked = Some((look, all.clone()));
    all
}

/// Read on until the look ends, `used` saying which addresses were.
fn read(s: &mut State, used: fn(&[u8; 20]) -> bool) {
    while s.acct.scan.as_ref().is_some_and(|x| x.phase == Phase::Running) {
        let all = ask(s);
        let bits: Vec<bool> = all.iter().map(used).collect();
        took(s, MAINNET, &all, Some(&bits), 0);
    }
}

pub fn running() -> State {
    let mut s = begun();
    let all = ask(&mut s);
    took(&mut s, MAINNET, &all, Some(&[false; 10]), 0);
    s
}

pub fn none_used() -> State {
    let mut s = begun();
    read(&mut s, |_| false);
    s
}

/// The list is full, and two more accounts were used.
pub fn no_room() -> State {
    let mut s = begun();
    s.acct.list = (0..8).map(account).collect();
    read(&mut s, |a| [0x89, 0x05].contains(&a[0]));
    s
}

pub fn unread() -> State {
    let mut s = running();
    let all = ask(&mut s);
    (0..3).for_each(|_| took(&mut s, MAINNET, &all, None, 0));
    s
}

fn phase(s: &State) -> Phase {
    s.acct.scan.as_ref().expect("a look").phase
}

fn looked(s: &State) -> u16 {
    s.acct.scan.as_ref().expect("a look").walk.looked()
}

pub fn scan_rules() {
    stop_and_go_on();
    a_read_that_does_not_come();
    used_accounts();
}

fn stop_and_go_on() {
    let mut s = running();
    assert_eq!((looked(&s), scan_said::button(&s)), (10, "Stop looking"));
    let all = ask(&mut s);
    press_scan(&mut s);
    assert!(job(&mut s, i64::MAX).is_none() && phase(&s) == Phase::Stopped);
    /* The read under way when it was stopped still counts. */
    took(&mut s, MAINNET, &all, Some(&[false; 10]), 0);
    assert_eq!((looked(&s), scan_said::button(&s)), (20, "Go on looking"));
    press_scan(&mut s);
    assert_eq!((looked(&s), phase(&s)), (20, Phase::Running), "on from where it stood");
    read(&mut s, |_| false);
    assert_eq!((looked(&s), scan_said::button(&s)), (40, "Look further"));
    press_scan(&mut s);
    read(&mut s, |_| false);
    assert_eq!(looked(&s), 80, "twenty more on each path");
    /* A press on the screen is the same press. */
    crate::pins::draw(&s, 720, crate::sides::USUAL);
    wallet_screen_proofs::wallet::screen::accounts::click::click(&mut s, Press::Footer(1));
    assert_eq!(phase(&s), Phase::Running);
}

fn a_read_that_does_not_come() {
    let mut s = running();
    let all = ask(&mut s);
    took(&mut s, MAINNET, &all, None, 5);
    assert_eq!(phase(&s), Phase::Running, "asked again");
    assert!(job(&mut s, 6).is_none(), "after a while");
    took(&mut s, MAINNET, &all, None, 5);
    took(&mut s, MAINNET, &all, None, 5);
    assert_eq!((phase(&s), looked(&s)), (Phase::Unread, 10));
    let said = scan_said::lines(&s).join(" ");
    assert!(said.contains("could not be checked") && !said.contains("No other account"));
    assert!(scan_said::home(&s).expect("a notice").1.contains("may hold money"));
    /* Neither another network's answer nor one for other addresses counts. */
    press_scan(&mut s);
    took(&mut s, 5, &all, Some(&[false; 10]), 0);
    took(&mut s, MAINNET, &all[1..], Some(&[false; 9]), 0);
    assert_eq!(looked(&s), 10);
    /* Nor one that comes once the wallet locked. */
    s.locked = true;
    took(&mut s, MAINNET, &all, Some(&[false; 10]), 0);
    s.locked = false;
    assert_eq!(looked(&s), 10);
}

fn used_accounts() {
    /* The keyring does not derive one here: it is asked for again. */
    let mut s = begun();
    let all = ask(&mut s);
    took(&mut s, MAINNET, &all, Some(&[true; 10]), 0);
    assert_eq!((phase(&s), looked(&s)), (Phase::KeyringSilent, 0));
    /* One in the list already stands, and the look goes on past it. */
    let mut s = begun();
    s.acct.list.push(account(20));
    read(&mut s, |_| false);
    assert_eq!((looked(&s), s.acct.list.len()), (40 + 20, 2));
    /* The Private side's own account is used, so it is named, not listed. */
    let mut s = begun();
    read(&mut s, |a| *a == [1; 20]);
    let scan = s.acct.scan.as_ref().expect("a look");
    assert_eq!((scan.settle, scan.found, s.acct.list.len()), (Some([1; 20]), 0, 1));
    let said = scan_said::lines(&s).join(" ");
    assert!(said.contains(" at m/44'/60'/0'/0/1 was used too"), "{said}");
    assert!(!said.contains("No other account of these words was used"), "{said}");
    let s = no_room();
    let said = scan_said::lines(&s);
    assert!(said.iter().any(|l| l.ends_with(" at m/44'/60'/9'/0/0")), "{said:?}");
    assert!(said.iter().any(|l| l.ends_with(" at m/44'/60'/0'/0/5")), "{said:?}");
    assert!(scan_said::home(&s).is_some());
    /* The same addresses read a second time name nobody twice. */
    let mut s = no_room();
    s.acct.scan = Some(Scan { beyond: s.acct.scan.expect("a look").beyond, ..Scan::new(MAINNET) });
    read(&mut s, |a| [0x89, 0x05].contains(&a[0]));
    assert_eq!(s.acct.scan.as_ref().expect("a look").beyond.len(), 2);
    let s = none_used();
    let said = scan_said::lines(&s).join(" ");
    for what in ["a transaction sent, ETH, NOX and USDC", "press Add account", "look further"] {
        assert!(said.contains(what), "{said}");
    }
    assert!(scan_said::home(&s).is_none());
}
