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

use super::path::{ACCOUNTS_PATH, HISTORY_PATH, KIND_PATH, NETWORK_PATH, VAULT_PATH, WORDS_PATH};
use super::save::{save_blob, save_file};
use super::unsealed::Unsealed;
use super::vfs::{deafen, on_disk, restart};

#[test]
fn a_record_is_kept_again_after_a_restart() {
    for path in [VAULT_PATH, WORDS_PATH, ACCOUNTS_PATH, HISTORY_PATH, KIND_PATH, NETWORK_PATH] {
        assert_eq!(save_file(path, b"first"), Ok(()));
        assert_eq!(save_file(path, b"second"), Ok(()));
        restart();
        assert_eq!(save_file(path, b"third"), Ok(()));
        assert_eq!(on_disk(path).as_deref(), Some(&b"third"[..]));
    }
}

#[test]
fn a_shorter_record_leaves_none_of_the_last_one() {
    assert_eq!(save_blob(b"a long record"), Ok(()));
    restart();
    assert_eq!(save_blob(b"short"), Ok(()));
    assert_eq!(on_disk(VAULT_PATH).as_deref(), Some(&b"short"[..]));
}

#[test]
fn a_store_that_does_not_answer_kept_nothing() {
    assert_eq!(save_blob(b"first"), Ok(()));
    deafen();
    assert_eq!(save_blob(b"second"), Err(Unsealed::Store));
    assert_eq!(on_disk(VAULT_PATH).as_deref(), Some(&b"first"[..]));
}

#[test]
fn a_failed_save_names_what_failed() {
    assert_eq!(Unsealed::from_store(-28), Unsealed::DiskFull);
    assert_eq!(Unsealed::from_store(-13), Unsealed::Store);
    assert_eq!(Unsealed::from_seal(-2), Unsealed::NoMachineKey);
    assert_eq!(Unsealed::from_seal(-5), Unsealed::Keyring);
}
