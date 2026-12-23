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

//! A new account takes its own hardened branch, an account restored at boot
//! takes the path its file kept, and the keyring is told which, read from
//! the source of the wallet.

const ADD: &str = include_str!("../../capsule_wallet_nonos/src/wallet/accounts/add.rs");
const RESTORE: &str = include_str!("../../capsule_wallet_nonos/src/wallet/accounts/restore.rs");
const OPEN: &str = include_str!("../../capsule_wallet_nonos/src/wallet/accounts/open.rs");
const DERIVE: &str = include_str!("../../capsule_wallet_nonos/src/wallet/ipc/derive.rs");

#[test]
fn a_new_account_takes_its_own_branch() {
    assert!(ADD.contains("match derive(state, index, true) {"));
    assert!(
        ADD.contains("let Some(index) = file::free_branch(&paths) else { return Added::Full };")
    );
}

#[test]
fn a_restored_account_takes_the_path_its_file_kept() {
    assert!(RESTORE.contains("let (index, branched) = owed.path(state.acct.list.len() as u8);"));
    assert!(RESTORE.contains("match derive(state, index, branched) {"));
    assert!(RESTORE.contains("state.acct.shown |= owed.shown;"));
    assert!(OPEN.contains("*slot = a.index | if a.branched { BRANCH } else { 0 };"));
    assert!(OPEN.contains("let shown = (state.acct.shown | SIGNED.load(Ordering::Relaxed))"));
}

#[test]
fn the_keyring_is_told_the_path() {
    assert!(DERIVE.contains("let mut payload = [0u8; 29];"));
    assert!(DERIVE.contains("payload[28] = branched as u8;"));
}
