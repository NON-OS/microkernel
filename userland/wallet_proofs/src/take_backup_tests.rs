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
//! A wallet saved to a backup file, wiped, and restored from it by the
//! keyring: the same 0x accounts on both paths, one wallet however often
//! it is asked, and nothing for another caller. The nox1 side is held to
//! the same file in capsule_shield (ops/pool_backup_test.rs).

use nonos_backup::format::Refused;
use nonos_backup::job::{run, text, Done, Job};
use nonos_backup::phrase::Phrase;
use nonos_hd::bip39::{entropy_to_words, seed_from_words, MAX_WORDS};
use nonos_hd::{derive_eth_key_at, derive_eth_key_branch};
use nonos_lock::argon2::Params;

use crate::protocol::ENOENT;
use crate::server::take_backup::take;
use crate::store::{KeyType, Store};

const FAST: Params = Params { m_kib: 65_536, t: 3, p: 1 };
const ME: u32 = 70;

fn curve(sk: &[u8; 32]) -> Option<[u8; 65]> {
    let mut out = [0u8; 65];
    (crate::server::secp::pubkey(sk, &mut out) == 65).then_some(out)
}

/// The keys of the first three accounts on each path; the address of an
/// account is its key's and nothing else.
fn keys(words: &[u16]) -> Vec<[u8; 32]> {
    let mut seed = [0u8; 64];
    assert!(seed_from_words(words, b"", &mut seed));
    let mut out = vec![];
    for i in 0..3 {
        let mut k = [0u8; 32];
        assert!(derive_eth_key_at(&seed, curve, i, &mut k));
        out.push(k);
        assert!(derive_eth_key_branch(&seed, curve, i, &mut k));
        out.push(k);
    }
    out
}

fn first(p: &Phrase) -> Option<[u8; 32]> {
    keys(p.words()).first().copied()
}

fn saved(words: &[u16]) -> Vec<u8> {
    let job = Job::Seal {
        words: text(words).unwrap(),
        password: b"twelve chars".to_vec(),
        salt: [9; 32],
        fingerprint: [1; 4],
        day: 20_811,
    };
    let Done::File(f) = run(job, FAST, &mut || {}) else { panic!("no file") };
    f
}

fn opened(file: Vec<u8>) -> Done {
    run(Job::Open { file, password: b"twelve chars".to_vec() }, FAST, &mut || {})
}

fn restore(store: &mut Store, owner: u32) -> Result<u32, i32> {
    take(store, owner, first, |s, key, _| {
        s.store(KeyType::Secp256k1Eth, key, owner, 0, 9).map_err(|_| -28)
    })
}

#[test]
fn a_wallet_saved_wiped_and_restored_has_the_same_accounts() {
    let mut words = [0u16; MAX_WORDS];
    entropy_to_words(&[0x2f; 32], &mut words);
    let before = keys(&words);
    let file = saved(&words);
    /* Another machine: a keyring that holds nothing. */
    let mut store = Store::new();
    let Done::Words(p, day) = opened(file) else { panic!("it opens") };
    assert_eq!((p.words(), day), (&words[..], 20_811));
    store.offer(ME, p.clone());
    let id = restore(&mut store, ME).unwrap();
    assert_eq!(store.holding(ME, &before[0]), Some(id));
    assert_eq!(keys(p.words()), before, "both paths");
}

#[test]
fn one_file_is_one_wallet_and_answers_only_who_opened_it() {
    let mut words = [0u16; MAX_WORDS];
    entropy_to_words(&[0x31; 32], &mut words);
    let Done::Words(p, _) = opened(saved(&words)) else { panic!("it opens") };
    let mut store = Store::new();
    assert_eq!(restore(&mut store, ME), Err(ENOENT), "nothing was opened");
    store.offer(ME, p.clone());
    assert_eq!(restore(&mut store, 71), Err(ENOENT), "another caller");
    let id = restore(&mut store, ME).unwrap();
    /* The answer was lost, or the same file is opened again. */
    assert_eq!(restore(&mut store, ME), Ok(id));
    store.offer(ME, p.clone());
    assert_eq!(restore(&mut store, ME), Ok(id));
    assert_eq!(store.count_owned_by(ME), 1, "never stored twice");
    store.withdraw(ME);
    assert_eq!(restore(&mut store, ME), Err(ENOENT), "said no, or done");
    /* Its owner ended: the words go with it. */
    store.offer(ME, p);
    store.drop_ended(|pid| pid != ME);
    assert!(store.offered(ME).is_none());
}

#[test]
fn a_file_cut_changed_or_too_long_gives_no_words() {
    let mut words = [0u16; MAX_WORDS];
    entropy_to_words(&[0x33; 32], &mut words);
    let good = saved(&words);
    let mut changed = good.clone();
    changed[100] ^= 0x10;
    assert_eq!(opened(changed), Done::Refused(Refused::Locked));
    assert_eq!(opened(good[..200].to_vec()), Done::Refused(Refused::Damaged));
    assert_eq!(opened([&good[..], &[0; 700]].concat()), Done::Refused(Refused::Damaged));
}
