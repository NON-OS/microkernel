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

//! An account's public key is public once it signed anything here or the
//! chain counts a transaction it sent, not shown yet only when the chain
//! read says none and nothing was signed here, and unknown otherwise; and
//! every request for a signature marks the account before the keyring signs.

use crate::accounts_key_status::{status, words, KeyStatus};

const CONFIRM: &str = include_str!("../../capsule_wallet_nonos/src/wallet/send/confirm_sign.rs");
const ACCOUNTS: &str =
    include_str!("../../capsule_wallet_nonos/src/wallet/screen/accounts/show.rs");
const SEND: &str = include_str!("../../capsule_wallet_nonos/src/wallet/publish/send_sign.rs");
const TYPED: &str = include_str!("../../capsule_wallet_nonos/src/wallet/publish/sign.rs");

#[test]
fn the_status_follows_what_is_known() {
    assert_eq!(status(false, Some(0)), KeyStatus::NotShown);
    assert_eq!(status(false, Some(1)), KeyStatus::Public);
    assert_eq!(status(true, Some(0)), KeyStatus::Public, "a message or permit signed here");
    assert_eq!(status(true, None), KeyStatus::Public);
    assert_eq!(status(false, None), KeyStatus::Unknown);
    assert_eq!(words(KeyStatus::NotShown), "Public key not shown by this wallet");
    assert!(
        ACCOUNTS.contains("was shown before a restore is unknown."),
        "the screen says the rest"
    );
    assert_eq!(words(KeyStatus::Public), "Public key is now public");
    assert!(words(KeyStatus::Unknown).starts_with("Unknown"));
}

#[test]
fn every_signature_marks_the_account_first() {
    for (src, call) in [
        (CONFIRM, "let raw = sign_tx("),
        (SEND, "let raw = sign_tx("),
        (TYPED, "keyring_call(s.vault.keyring_port, OP_SIGN_TYPED_DATA"),
    ] {
        let mark = src.find("crate::wallet::accounts::signing(");
        let sign = src.find(call);
        assert!(matches!((mark, sign), (Some(m), Some(c)) if m < c), "{call}");
    }
}
