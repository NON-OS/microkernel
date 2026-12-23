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

//! A key id carries the generation of the keyring run that made it: after a
//! restart an id a capsule still holds is refused as stale on every op that
//! takes one, is told apart from an id that was never made, and never
//! reaches a key the new run made, not even the same owner's.

use super::keyring_owner_rig::{put, A, B, SECRET};
use crate::store::{KeyType, Store, StoreError};

fn run(generation: u16) -> Store {
    let mut s = Store::new();
    s.set_generation(generation);
    s
}

#[test]
fn an_id_carries_its_runs_generation() {
    let mut s = run(0x5a5a);
    let id = put(&mut s, A).ok().expect("stored");
    assert_eq!(id >> 16, 0x5a5a);
    assert!(!s.stale(id));
    assert!(run(0x5a5b).stale(id));
}

#[test]
fn an_id_of_an_earlier_run_is_stale_on_every_op_and_reaches_no_new_key() {
    let mut first = run(7);
    let old = put(&mut first, A).ok().expect("stored");
    let mut s = run(8);
    let new = put(&mut s, A).ok().expect("the same owner's key in the new run");
    assert_ne!(old, new, "the new run's ids are its own");
    assert!(matches!(s.retrieve(old, A), Err(StoreError::Stale)));
    assert!(matches!(s.metadata(old, A), Err(StoreError::Stale)));
    assert!(matches!(s.lock(old, A), Err(StoreError::Stale)));
    assert!(matches!(s.unlock(old, A), Err(StoreError::Stale)));
    assert!(matches!(s.delete(old, A), Err(StoreError::Stale)));
    assert_eq!(s.retrieve(new, A).ok().as_deref(), Some(&SECRET[..]), "the new key is untouched");
}

#[test]
fn an_id_this_run_never_made_is_not_found_not_stale() {
    let mut s = run(9);
    let id = put(&mut s, B).ok().expect("stored");
    assert!(matches!(s.retrieve(id + 1, B), Err(StoreError::NotFound)));
    assert!(matches!(s.retrieve(id, A), Err(StoreError::AccessDenied)), "another owner's");
}

#[test]
fn a_new_run_never_takes_generation_zero() {
    assert_eq!(Store::pick_generation(Some(0x1234), 0), 0x1234);
    assert_eq!(Store::pick_generation(Some(0), 0), 1);
    assert_eq!(Store::pick_generation(None, 0x0001_0001), 1, "folded, then never 0");
    assert_eq!(Store::pick_generation(None, 0x00ab_0000), 0x00ab);
}

#[test]
fn the_low_half_wraps_past_zero_and_past_ids_still_held() {
    let mut s = run(3);
    let first = put(&mut s, A).ok().expect("stored");
    for _ in 0..0xFFFF {
        let id = s.store(KeyType::Symmetric, &SECRET, B, 0, 0).ok().expect("room");
        assert_ne!(id & 0xFFFF, 0, "never a low half of 0");
        assert_ne!(id, first, "never an id still held");
        assert_eq!(id >> 16, 3);
        assert!(s.delete(id, B).is_ok(), "deleted");
    }
}

#[test]
fn every_op_that_takes_a_key_id_answers_a_stale_one_as_stale() {
    let handlers = [
        ("delete", include_str!("../../capsule_keyring/src/server/handlers/delete.rs")),
        ("lock", include_str!("../../capsule_keyring/src/server/handlers/lock.rs")),
        ("metadata", include_str!("../../capsule_keyring/src/server/handlers/metadata.rs")),
        ("retrieve", include_str!("../../capsule_keyring/src/server/handlers/retrieve.rs")),
        ("sign_stake", include_str!("../../capsule_keyring/src/server/handlers/sign_stake.rs")),
        (
            "sign_stake_approve",
            include_str!("../../capsule_keyring/src/server/handlers/sign_stake_approve.rs"),
        ),
        (
            "sign_stake_locked",
            include_str!("../../capsule_keyring/src/server/handlers/sign_stake_locked.rs"),
        ),
        ("sign_tx", include_str!("../../capsule_keyring/src/server/handlers/sign_tx.rs")),
        ("sign_unstake", include_str!("../../capsule_keyring/src/server/handlers/sign_unstake.rs")),
        ("store", include_str!("../../capsule_keyring/src/server/handlers/store.rs")),
        ("unlock", include_str!("../../capsule_keyring/src/server/handlers/unlock.rs")),
        ("vault_seal", include_str!("../../capsule_keyring/src/server/handlers/vault_seal.rs")),
        (
            "wallet_address",
            include_str!("../../capsule_keyring/src/server/handlers/wallet_address.rs"),
        ),
        (
            "wallet_derive",
            include_str!("../../capsule_keyring/src/server/handlers/wallet_derive.rs"),
        ),
        (
            "wallet_export",
            include_str!("../../capsule_keyring/src/server/handlers/wallet_export.rs"),
        ),
        ("shield", include_str!("../../capsule_keyring/src/server/handlers/shield.rs")),
    ];
    for (name, src) in handlers {
        assert!(src.contains("StoreError::Stale") && src.contains("ESTALE"), "{name}");
    }
    let errno = include_str!("../../capsule_keyring/src/protocol/errno.rs");
    assert!(errno.contains("pub const ESTALE: i32 = -116;"));
}
