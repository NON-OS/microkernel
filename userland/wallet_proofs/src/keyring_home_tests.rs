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

//! The kept homes' keys in the keyring (capsule_keyring/src/home/, and the
//! passphrase key of lock/keeper.rs): a right check hands back a key the
//! record never holds; the master opens under that key and this machine's
//! root alone; a new passphrase seals the same master again, and the record
//! is taken only once it did; each listing's key opens for that listing
//! alone; a lock wipes the open master; and only the personality's run
//! role is answered, by the sender the kernel names.

use nonos_lock::home_wire::{E_LOCKED, E_NOKEEP, OP_HOME_NEW, OP_HOME_OPEN};
use nonos_lock::verify::{derive, Opened};
use nonos_lock::wire::{E_INVAL, E_WRONG, OK};
use nonos_lock::{record::PARAMS, Record};

use crate::server::home::answer::{answer, may_ask, past_homes, RUN_ROLE};
use crate::server::home::homes::Opened as HomesOpened;
use crate::server::home::seal::{kek, open_key, open_master, seal_key, MASTER_SEALED_LEN};
use crate::server::home::Homes;
use crate::server::lock_keeper::{Keeper, Outcome};

const SALT: [u8; 16] = [0x33; 16];
const PASS: &[u8] = b"lantern orchard 42";
const OTHER: &[u8] = b"brand new words here";
const ROOT: [u8; 32] = [0x71; 32];
const LISTING: &[u8] = b"deb:nonos-simplex-core";
/// Every answer below is asked at NOW, the shell heard at NOW.
const NOW: i64 = 1_000_000;

fn fresh(seed: u8) -> impl FnMut() -> Option<[u8; 44]> {
    let mut n = seed;
    move || {
        n = n.wrapping_add(1);
        let mut out = [n; 44];
        out[43] = 0xA5;
        Some(out)
    }
}

fn heard() -> Homes {
    let mut h = Homes::default();
    h.heard(NOW);
    h
}

fn keeper_with(pass: &[u8]) -> Keeper {
    let mut k = Keeper::new();
    assert_eq!(k.set(b"", pass, &SALT, 0, &mut |_, _| true), Outcome::Taken);
    k
}

fn key_of(k: &mut Keeper, pass: &[u8]) -> [u8; 32] {
    match k.check_keyed(pass, 0) {
        (Outcome::Taken, Some(key)) => key.0,
        (o, _) => panic!("no key: {o:?}"),
    }
}

#[test]
fn a_right_check_hands_back_a_key_the_record_never_holds() {
    let mut k = keeper_with(PASS);
    let key = key_of(&mut k, PASS);
    assert_eq!(key_of(&mut k, PASS), key, "the same passphrase gives the same key");
    assert!(k.record().unwrap().keyed);
    let bytes = k.record().unwrap().encode();
    assert!(!bytes.windows(32).any(|w| w == key), "the key is in the record");
    assert_ne!(k.record().unwrap().tag, key);
    assert!(matches!(k.check_keyed(b"not the passphrase", 0), (Outcome::Wrong, None)));
    let mut other = keeper_with(OTHER);
    assert_ne!(key_of(&mut other, OTHER), key);
}

#[test]
fn a_record_from_before_keys_is_made_keyed_at_its_next_right_check() {
    let tag = derive(PASS, &SALT, PARAMS, &mut || {}).unwrap();
    let old = Record { keyed: false, params: PARAMS, salt: SALT, tag, failures: 2 };
    let mut k = Keeper::new();
    assert_eq!(k.load(Record::decode(&old.encode()).unwrap(), 0), Outcome::Taken);
    assert!(!k.record().unwrap().keyed);
    assert!(matches!(k.check_keyed(b"not it at all", 0), (Outcome::Wrong, None)));
    assert!(!k.record().unwrap().keyed, "a wrong entry makes nothing again");
    let key = key_of(&mut k, PASS);
    let made = k.record().unwrap();
    assert!(made.keyed);
    assert_eq!(made.salt, SALT);
    assert_ne!(made.tag, tag, "the old tag stays behind");
    assert_eq!(key_of(&mut k, PASS), key);
    assert!(matches!(nonos_lock::verify::open(&old, PASS, &mut || {}), Ok(Opened::Unkeyed)));
}

#[test]
fn a_change_seals_again_before_the_new_record_is_taken() {
    let mut k = keeper_with(PASS);
    let old = key_of(&mut k, PASS);
    let mut seen = None;
    let taken = k.set(PASS, OTHER, &[9u8; 16], 0, &mut |prior, new| {
        seen = Some((prior.map(|p| p.0), new.0));
        false
    });
    assert_eq!(taken, Outcome::NotKept);
    assert_eq!(seen.unwrap().0, Some(old), "keep is shown the current key");
    assert_eq!(key_of(&mut k, PASS), old, "the old record stands");
    assert!(matches!(k.check_keyed(OTHER, 0), (Outcome::Wrong, None)));
    let mut handed = None;
    assert_eq!(
        k.set(PASS, OTHER, &[9u8; 16], 0, &mut |_, new| {
            handed = Some(new.0);
            true
        }),
        Outcome::Taken
    );
    assert_eq!(
        key_of(&mut k, OTHER),
        handed.unwrap(),
        "keep is shown the key the new passphrase opens"
    );
    assert!(matches!(k.check_keyed(PASS, 0), (Outcome::Wrong, None)));
}

#[test]
fn the_master_opens_under_this_passphrase_and_this_machine_alone() {
    let pass = [1u8; 32];
    let mut h = heard();
    assert_eq!(h.unlock(&ROOT, &pass, &mut fresh(0)), HomesOpened::Made);
    let master = *h.master().unwrap();
    let sealed = h.sealed().unwrap().to_vec();
    assert_eq!(sealed.len(), MASTER_SEALED_LEN);
    assert!(!sealed.windows(32).any(|w| w == master));
    assert_eq!(open_master(&kek(&ROOT, &pass).unwrap(), &sealed), Ok(master));
    assert!(open_master(&kek(&ROOT, &[2u8; 32]).unwrap(), &sealed).is_err(), "another passphrase");
    assert!(open_master(&kek(&[0x72; 32], &pass).unwrap(), &sealed).is_err(), "another machine");
    let mut back = heard();
    back.taken(Some(sealed.clone()));
    assert_eq!(back.unlock(&ROOT, &pass, &mut fresh(9)), HomesOpened::Open);
    assert_eq!(back.master(), Some(&master));
}

#[test]
fn a_master_that_does_not_open_is_kept_and_never_drawn_again() {
    let mut h = heard();
    assert_eq!(h.unlock(&ROOT, &[1u8; 32], &mut fresh(0)), HomesOpened::Made);
    let sealed = h.sealed().unwrap().to_vec();
    let mut other = heard();
    other.taken(Some(sealed.clone()));
    assert_eq!(other.unlock(&ROOT, &[2u8; 32], &mut fresh(5)), HomesOpened::Stuck);
    assert!(other.stuck());
    assert_eq!(other.sealed(), Some(&sealed[..]));
    assert_eq!(other.master(), None);
    let (status, body) =
        answer(&mut other, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!((status, body.len()), (E_WRONG, 0));
    assert!(!other.rekey(&ROOT, &[3u8; 32], &[7u8; 12]), "nothing open to seal again");
    assert_eq!(other.sealed(), Some(&sealed[..]));
}

#[test]
fn a_new_passphrase_seals_the_same_master_and_every_home_key_still_opens() {
    let (old, new) = ([1u8; 32], [2u8; 32]);
    let mut h = heard();
    h.unlock(&ROOT, &old, &mut fresh(0));
    h.written();
    let master = *h.master().unwrap();
    let (status, body) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(3));
    assert_eq!(status, OK);
    let (key, sealed_key) = body.split_at(32);
    assert!(h.rekey(&ROOT, &new, &[7u8; 12]));
    let sealed = h.sealed().unwrap().to_vec();
    assert_eq!(open_master(&kek(&ROOT, &new).unwrap(), &sealed), Ok(master));
    assert!(
        open_master(&kek(&ROOT, &old).unwrap(), &sealed).is_err(),
        "the old passphrase opens it no more"
    );
    // After a restart under the new passphrase, the home's key is the same.
    let mut back = heard();
    back.taken(Some(sealed));
    assert_eq!(back.unlock(&ROOT, &new, &mut fresh(8)), HomesOpened::Open);
    let (status, opened) =
        answer(&mut back, true, OP_HOME_OPEN, &payload(LISTING, sealed_key), NOW, &mut fresh(4));
    assert_eq!((status, &opened[..]), (OK, key));
}

#[test]
fn a_listing_key_opens_for_its_listing_and_master_alone() {
    let (master, other) = ([5u8; 32], [6u8; 32]);
    let key = [9u8; 32];
    let sealed = seal_key(&master, LISTING, &key, &[3u8; 12]).unwrap();
    assert!(!sealed.windows(32).any(|w| w == key));
    assert_eq!(open_key(&master, LISTING, &sealed), Ok(key));
    assert!(open_key(&master, b"deb:nonos-simplex-chat", &sealed).is_err(), "one as long");
    assert!(open_key(&master, b"linux.kali.nonos-simplex-chat", &sealed).is_err());
    assert!(open_key(&other, LISTING, &sealed).is_err());
    assert!(seal_key(&master, b"Linux/../x", &key, &[3u8; 12]).is_err());
    assert!(seal_key(&master, &[b'a'; 49], &key, &[3u8; 12]).is_err());
}

fn payload(listing: &[u8], rest: &[u8]) -> Vec<u8> {
    let mut v = vec![listing.len() as u8];
    v.extend_from_slice(listing);
    v.extend_from_slice(rest);
    v
}

#[test]
fn a_lock_wipes_the_master_and_no_key_is_had_until_the_next_right_check() {
    let pass = [1u8; 32];
    let mut h = heard();
    h.unlock(&ROOT, &pass, &mut fresh(0));
    h.written();
    let (status, body) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(2));
    assert_eq!(status, OK);
    let sealed_key = body[32..].to_vec();
    h.shut();
    assert_eq!(h.master(), None);
    for (op, rest) in [(OP_HOME_NEW, &[][..]), (OP_HOME_OPEN, &sealed_key[..])] {
        let (status, body) = answer(&mut h, true, op, &payload(LISTING, rest), NOW, &mut fresh(3));
        assert_eq!((status, body.len()), (E_LOCKED, 0), "op {op}");
    }
    assert!(h.sealed().is_some(), "a lock keeps the sealed master");
    assert_eq!(h.unlock(&ROOT, &pass, &mut fresh(4)), HomesOpened::Open);
    let (status, key) =
        answer(&mut h, true, OP_HOME_OPEN, &payload(LISTING, &sealed_key), NOW, &mut fresh(5));
    assert_eq!((status, &key[..]), (OK, &body[..32]));
}

#[test]
fn a_machine_that_keeps_no_homes_says_so() {
    let mut h = heard();
    for held in [false, true] {
        let (status, _) =
            answer(&mut h, held, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(0));
        assert_eq!(status, E_NOKEEP);
    }
}

#[test]
fn a_body_that_is_no_listing_is_refused() {
    let mut h = heard();
    h.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    for bad in [vec![], vec![40, b'a'], payload(b"UPPER", &[]), payload(b"", &[])] {
        let (status, body) = answer(&mut h, true, OP_HOME_NEW, &bad, NOW, &mut fresh(1));
        assert_eq!((status, body.len()), (E_INVAL, 0), "{bad:?}");
    }
    let (status, _) =
        answer(&mut h, true, OP_HOME_OPEN, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, E_INVAL, "an open names the sealed key");
    let (status, _) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, b"x"), NOW, &mut fresh(1));
    assert_eq!(status, E_INVAL, "a new one takes nothing after the listing");
}

fn registry(name: &[u8]) -> Option<u32> {
    match name {
        b"app.linux.run" => Some(30),
        b"app.linux.install" => Some(31),
        b"app.linux.term" => Some(32),
        b"desktop_shell" => Some(10),
        b"app.simplex" => Some(33),
        _ => None,
    }
}

#[test]
fn only_the_run_role_is_answered_by_the_sender_the_kernel_names() {
    assert_eq!(RUN_ROLE, b"app.linux.run");
    for pid in [30, 31, 32, 10, 33, 99, 0] {
        for op in [OP_HOME_NEW, OP_HOME_OPEN] {
            assert_eq!(may_ask(op, pid, registry), pid == 30, "op {op} pid {pid}");
        }
    }
    for op in (0..128u16).filter(|op| ![OP_HOME_NEW, OP_HOME_OPEN].contains(op)) {
        assert!(!may_ask(op, 30, registry), "op {op} is no home op");
    }
    assert!(!may_ask(OP_HOME_NEW, 0, |_| Some(0)), "pid 0 is no one");
    assert!(!may_ask(OP_HOME_NEW, 30, |_| None), "a role no one holds admits no one");
}

/// The run role runs a program no one verified, so the keyring answers it
/// for its homes and for nothing else, whatever op it names; every other
/// sender is left to the rule of the op it asks.
#[test]
fn the_run_role_is_refused_every_op_but_the_two() {
    for op in 0..=u16::MAX {
        let home = [OP_HOME_NEW, OP_HOME_OPEN].contains(&op);
        assert_eq!(past_homes(op, 30, registry), !home, "op {op}");
        assert!(!past_homes(op, 10, registry), "op {op} of the shell");
    }
    assert!(!past_homes(1, 30, |_| None));
    let d = include_str!("../../capsule_keyring/src/server/dispatch.rs");
    let body = &d[d.find("pub fn dispatch(").unwrap()..];
    let gate = body.find("if crate::home::past_homes(req.op, sender_pid,").expect("asked");
    assert!(gate < body.find("adopt(store").unwrap(), "before anything is done for the sender");
}

/// Dispatch sends a home op to the home handler before it looks at any
/// other wire, so no op of the lock, the roots or the git credentials, nor
/// one the keyring itself names below 80, may share a number with them.
#[test]
fn the_home_ops_share_no_number_with_another_wire() {
    let others: Vec<u16> = nonos_lock::wire::OPS
        .iter()
        .chain(nonos_lock::roots_wire::OPS.iter())
        .chain(nonos_gitcred::wire::OPS.iter())
        .copied()
        .collect();
    for op in nonos_lock::home_wire::OPS {
        assert!(!others.contains(&op), "op {op} is another wire's");
        assert!(op >= 80, "op {op} is among the keyring's own");
    }
    let mut all = others.clone();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), others.len(), "two wires share an op: {others:?}");
}

#[test]
fn no_new_home_is_keyed_while_the_shell_is_not_heard() {
    use crate::server::home::homes::HEARD_MS;
    let mut h = Homes::default();
    h.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    h.written();
    let (status, body) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!((status, body.len()), (E_LOCKED, 0), "never heard");
    h.heard(NOW - HEARD_MS);
    let (status, _) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, OK, "heard HEARD_MS ago");
    h.heard(NOW - HEARD_MS - 1);
    let (status, _) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, E_LOCKED, "heard longer ago");
    h.heard(NOW + 5);
    let (status, _) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, E_LOCKED, "a time to come is no hearing");
    // A home made before still opens: only new ones wait for the shell.
    h.heard(NOW);
    let (_, body) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(2));
    h.heard(NOW - 10 * HEARD_MS);
    let (status, key) =
        answer(&mut h, true, OP_HOME_OPEN, &payload(LISTING, &body[32..]), NOW, &mut fresh(3));
    assert_eq!((status, &key[..]), (OK, &body[..32]));
}

#[test]
fn opens_are_held_to_a_few_a_minute() {
    use crate::server::home::homes::{OPENS, OPEN_WINDOW_MS};
    let mut h = heard();
    h.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    h.written();
    let (_, body) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    let sealed = body[32..].to_vec();
    for n in 0..OPENS {
        let (status, _) = answer(
            &mut h,
            true,
            OP_HOME_OPEN,
            &payload(LISTING, &sealed),
            NOW + i64::from(n),
            &mut fresh(2),
        );
        assert_eq!(status, OK, "open {n}");
    }
    let (status, body) =
        answer(&mut h, true, OP_HOME_OPEN, &payload(LISTING, &sealed), NOW + 100, &mut fresh(2));
    assert_eq!((status, body.len()), (nonos_lock::wire::E_BUSY, 0));
    let (status, _) = answer(
        &mut h,
        true,
        OP_HOME_OPEN,
        &payload(LISTING, &sealed),
        NOW + OPEN_WINDOW_MS,
        &mut fresh(2),
    );
    assert_eq!(status, OK, "a new window");
    // A wrong seal counts too: it cannot be tried without end.
    let mut g = heard();
    g.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    for _ in 0..OPENS {
        let (status, _) =
            answer(&mut g, true, OP_HOME_OPEN, &payload(LISTING, &[7u8; 72]), NOW, &mut fresh(2));
        assert_eq!(status, E_WRONG);
    }
    let (status, _) =
        answer(&mut g, true, OP_HOME_OPEN, &payload(LISTING, &[7u8; 72]), NOW, &mut fresh(2));
    assert_eq!(status, nonos_lock::wire::E_BUSY);
}

/// A master drawn at a right check keys no home until the shell says the
/// blob that carries it is on the disk: a power cut or a failed write before
/// that would lose every home keyed under it.
#[test]
fn no_home_is_keyed_under_a_master_not_yet_on_the_disk() {
    use nonos_lock::wire::E_BUSY;
    let mut h = heard();
    assert_eq!(h.unlock(&ROOT, &[1u8; 32], &mut fresh(0)), HomesOpened::Made);
    assert!(!h.on_disk());
    let (status, body) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!((status, body.len()), (E_BUSY, 0), "made, not written");
    h.written();
    assert!(h.on_disk());
    let (status, body) =
        answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, OK, "written");
    assert!(!body.is_empty());
}

#[test]
fn a_master_read_back_from_the_disk_is_on_it() {
    let mut made = heard();
    made.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    let sealed = made.sealed().map(<[u8]>::to_vec);
    let mut h = heard();
    h.taken(sealed);
    assert_eq!(h.unlock(&ROOT, &[1u8; 32], &mut fresh(9)), HomesOpened::Open);
    assert!(h.on_disk());
    let (status, _) = answer(&mut h, true, OP_HOME_NEW, &payload(LISTING, &[]), NOW, &mut fresh(1));
    assert_eq!(status, OK);
    // One drawn this boot and not yet written, then the disk's read back
    // over it: what the disk holds is on the disk.
    assert!(!made.on_disk());
    made.taken(h.sealed().map(<[u8]>::to_vec));
    assert!(made.on_disk());
}

#[test]
fn only_the_blob_held_says_the_master_is_on_the_disk() {
    use crate::server::home::rule::kept_is_held;
    assert!(kept_is_held(b"blob", b"blob"));
    assert!(!kept_is_held(b"blob", b"blob2"));
    assert!(!kept_is_held(b"blob", b"blo"));
    assert!(!kept_is_held(b"", b""), "none held: nothing is on the disk");
}

/// A sealed master that does not open keeps every change back until the
/// person gives the kept chats up; giving them up is refused while they open.
#[test]
fn a_stuck_master_is_given_up_only_when_asked_and_only_when_stuck() {
    use crate::server::home::rule::{may_give_up, not_kept};
    use nonos_lock::wire::{E_BUSY, E_STUCK};
    assert_eq!(not_kept(true), E_STUCK);
    assert_eq!(not_kept(false), E_BUSY);
    assert!(may_give_up(false, false));
    assert!(may_give_up(false, true));
    assert!(may_give_up(true, true));
    assert!(!may_give_up(true, false));

    let mut made = heard();
    made.unlock(&ROOT, &[1u8; 32], &mut fresh(0));
    let mut h = heard();
    h.taken(made.sealed().map(<[u8]>::to_vec));
    assert_eq!(h.unlock(&ROOT, &[2u8; 32], &mut fresh(3)), HomesOpened::Stuck);
    assert!(h.stuck());
    h.forget();
    assert!(!h.stuck());
    assert!(h.sealed().is_none());
    assert_eq!(h.unlock(&ROOT, &[2u8; 32], &mut fresh(4)), HomesOpened::Made);
    assert!(!h.on_disk(), "the new master waits for its blob");
}
