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

//! What a person meets when a peer stops answering: a backup the keyring
//! never finishes is stopped at its limit and said as such, and a private
//! payment the keyring would not sign leaves no stale settle account for
//! the next one to trip on.

use wallet_screen_proofs::wallet::backup::flow::{LIMIT_MS, SILENT};
use wallet_screen_proofs::wallet::backup::{tick, Step};
use wallet_screen_proofs::wallet::send::{sign_draft, Sender};

use crate::private_states::review;

fn waiting(since_ms: i64) -> wallet_screen_proofs::wallet::state::State {
    let mut s = crate::backup_states::making();
    s.backup.password = "correct horse battery".into();
    s.backup.again = "correct horse battery".into();
    s.backup.since_ms = since_ms;
    s
}

#[test]
fn a_backup_the_keyring_never_finishes_is_stopped_at_its_limit() {
    let now = nonos_libc::mk_uptime_ms();
    let mut s = waiting(now - LIMIT_MS as i64 - 1);
    assert!(tick(&mut s));
    assert_eq!(s.backup.step, Step::Stopped(SILENT));
    assert!(s.backup.password.is_empty() && s.backup.again.is_empty(), "wiped");
}

#[test]
fn a_backup_inside_its_limit_is_still_asked_after() {
    let mut s = waiting(nonos_libc::mk_uptime_ms());
    tick(&mut s);
    assert_ne!(s.backup.step, Step::Stopped(SILENT), "the keyring is asked, not given up on");
}

#[test]
fn a_settle_the_keyring_would_not_sign_forgets_the_settle_account() {
    let mut s = review();
    let d = s.shield_ui.flow.draft.clone().expect("a call under review");
    assert_eq!(d.from, Sender::Settle);
    assert!(sign_draft(&mut s, &d, b"SHIELD").is_err(), "no keyring on the host");
    assert!(s.acct.settle.is_none(), "derived again for the next payment");
}

#[test]
fn a_payment_the_keyring_would_not_sign_keeps_the_settle_account() {
    let mut s = review();
    let mut d = s.shield_ui.flow.draft.clone().expect("a call under review");
    d.from = Sender::Open;
    assert!(sign_draft(&mut s, &d, b"send").is_err());
    assert!(s.acct.settle.is_some());
}
