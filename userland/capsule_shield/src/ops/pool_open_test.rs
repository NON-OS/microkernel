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

use shield_wire::field;

use super::super::pool_state::pool_state;
use super::super::{lock, pool_address, pool_session};
use super::pool_open;

const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                     abandon abandon about";
const POOL: &str = "0xafd32f7b0e40844257853473602f8cb6570e21e2";

// One test: the open account is one for the whole service.
#[test]
fn an_account_opens_on_a_pool_answers_its_state_and_closes_at_lock() {
    let _gate = super::super::pool_session::GATE.lock().unwrap_or_else(|e| e.into_inner());
    let closed = pool_state().expect("a state");
    assert_eq!(closed.text().trim_end(), "open=0");

    for bad in [
        &["1", POOL, "100"][..],
        &["one", POOL, "100", WORDS],
        &["1", "7070", "100", WORDS],
        &["1", POOL, "soon", WORDS],
        &["5", POOL, "100", WORDS],
        // Only the pool the config pins, on its chain.
        &["1", "0x7070707070707070707070707070707070707070", "100", WORDS],
        &["11155111", POOL, "100", WORDS],
    ] {
        assert!(pool_open(bad).is_err(), "{:?}", &bad[..bad.len().min(3)]);
    }
    let Err(why) = pool_open(&["1", POOL, "100", "abandon abandon zebra"]) else { panic!() };
    assert!(!why.contains("zebra"), "{why}");
    assert_eq!(pool_state().expect("a state").text().trim_end(), "open=0");

    let opened = pool_open(&["1", POOL, "100", WORDS]).expect("opens");
    let want = pool_address(&[WORDS]).expect("an address");
    assert_eq!(field(opened.text(), "address"), field(want.text(), "address"));
    let state = pool_state().expect("a state");
    assert_eq!(state.text(), opened.text());
    assert_eq!(field(state.text(), "open"), Some("1"));
    assert_eq!(field(state.text(), "chain"), Some("1"));
    assert_eq!(field(state.text(), "pool"), Some(POOL));
    // Nothing is read yet: no balance is claimed before the first sync.
    assert_eq!(field(state.text(), "read_to"), None);
    assert_eq!(field(state.text(), "held"), None);

    lock().expect("locks");
    assert_eq!(pool_state().expect("a state").text().trim_end(), "open=0");

    // A lock while a job holds the account: the job is told, and once it
    // ends the account is closed, whatever the job made of it.
    pool_open(&["1", POOL, "100", WORDS]).expect("opens again");
    let ran = pool_session::with(|_| {
        assert!(!pool_session::locked());
        lock().expect("locks");
        assert!(pool_session::locked(), "the job asks a node nothing more");
        let Err(why) = pool_open(&["1", POOL, "100", WORDS]) else { panic!("opened under a job") };
        assert!(why.ends_with(shield_wire::POOL_BUSY), "the wallet asks again on it: {why}");
        Ok(())
    });
    assert_eq!(ran, Err(String::from(pool_session::SHUT)));
    assert!(!pool_session::locked());
    assert_eq!(pool_state().expect("a state").text().trim_end(), "open=0");
}
