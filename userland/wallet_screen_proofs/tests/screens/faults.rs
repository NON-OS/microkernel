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
use wallet_screen_proofs::wallet::state::{State, VIEW_BACKUP, VIEW_REMOVE};

use crate::private_states::review;

fn waiting(since_ms: i64) -> State {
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
fn a_check_or_a_locked_save_the_keyring_never_ends_says_no_save_failed() {
    let old = nonos_libc::mk_uptime_ms() - LIMIT_MS as i64 - 1;
    let mut s = waiting(old);
    s.backup.step = Step::Reopening;
    assert!(tick(&mut s) && s.backup.step == Step::Retype);
    assert!(s.backup.said.is_some_and(|w| w.contains("as it was")), "{:?}", s.backup.said);
    let mut s = waiting(old);
    s.backup.drop_it();
    assert!(tick(&mut s) && s.backup.step == Step::Form && s.backup.said.is_none());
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

/// A wallet the disk keeps, a call of the pool under review.
fn saved() -> State {
    let mut s = review();
    (s.vault.saved, s.vault.wallet_id) = (true, 4);
    s
}

#[test]
fn a_keyring_restart_locks_the_window_once_says_so_and_forgets_its_ids() {
    use wallet_screen_proofs::wallet::event::locking::stale::{check, LOCKED_AGAIN};
    let mut s = saved();
    assert!(!check(&mut s, false), "no ESTALE, no lock");
    assert!(check(&mut s, true));
    assert!(s.locked && s.vault.stale);
    assert_eq!(s.failure, Some(LOCKED_AGAIN));
    assert!(s.acct.settle.is_none(), "no id of the run that ended is kept");
    assert!(s.shield_ui.flow.draft.is_none() || s.locked, "nothing is signed while locked");
    assert!(!check(&mut s, true), "locked once, not on every answer");
}

#[test]
fn an_unlock_after_a_restart_opens_only_the_account_that_was_open() {
    use wallet_screen_proofs::wallet::event::locking::stale::{recover, restarted};
    let mut s = saved();
    restarted(&mut s);
    /* No keyring on the host: the vault does not open again, so the
     * window stays locked, says why, and the next unlock tries again. */
    assert!(!recover(&mut s));
    assert!(s.locked && s.vault.stale);
    assert!(s.failure.is_some_and(|f| f.contains("stays locked")), "{:?}", s.failure);
}

#[test]
fn an_unlock_never_gives_back_another_account() {
    use wallet_screen_proofs::wallet::event::locking::stale::{recover, restarted};
    let mut s = saved();
    let was = s.acct.address;
    restarted(&mut s);
    /* The vault read in the background names account 0 meanwhile. */
    s.acct.address = [0x99; 20];
    assert!(!recover(&mut s) && s.vault.was_open == was, "what it is held against stays");
}

#[test]
fn a_wallet_in_memory_only_is_gone_with_the_keyring_and_said_to_be() {
    use wallet_screen_proofs::wallet::event::locking::stale::{check, IN_MEMORY};
    let mut s = review();
    (s.vault.saved, s.vault.present, s.vault.wallet_id) = (false, true, 4);
    s.custody.recover_len = 4;
    assert!(check(&mut s, true));
    assert_eq!(s.failure, Some(IN_MEMORY));
    assert!(!s.locked && !s.vault.stale, "nothing to unlock");
    assert_eq!((s.vault.wallet_id, s.acct.address), (0, [0; 20]));
    assert!(!s.acct.address_ready && s.custody.recover_len == 0);
    assert!(s.broadcast.sent.list.is_empty() && s.shield_ui.flow.draft.is_none());
    assert!(!s.vault.restore_tried, "another wallet stored here is read again");
    assert!(!check(&mut s, true), "no wallet, no id of the run that ended");
    assert_eq!(s.failure, Some(IN_MEMORY));
}

#[test]
fn a_restart_on_the_removal_screen_removes_nothing_and_says_so() {
    use wallet_screen_proofs::wallet::event::locking::stale::{check, NOT_REMOVED};
    for checking in [false, true] {
        let mut s = crate::remove_states::proved();
        (s.vault.saved, s.vault.wallet_id, s.remove.checking) = (true, 1, checking);
        s.view = if checking { VIEW_BACKUP } else { VIEW_REMOVE };
        assert!(check(&mut s, true) && s.locked);
        assert_eq!(s.failure, Some(NOT_REMOVED));
        assert!(!s.remove.proved, "asked again after the unlock");
    }
}

#[test]
fn a_removal_the_keyring_restarted_in_ends_removed() {
    use wallet_screen_proofs::wallet::event::locking::stale::check;
    use wallet_screen_proofs::wallet::remove::{act::gone, wipe::Left};
    let mut s = crate::remove_states::proved();
    (s.vault.saved, s.vault.wallet_id) = (true, 1);
    gone(&mut s, &Left::default());
    /* The ESTALE its keys were answered with locks nothing. */
    assert!(!check(&mut s, true) && !s.locked && s.failure.is_none());
    const FORGET: &str = include_str!("../../../capsule_wallet_nonos/src/wallet/ipc/forget.rs");
    assert!(FORGET.contains("Ok(()) | Err(ESTALE))"), "a key of the last run is gone");
}

#[test]
fn a_restore_ends_when_the_keyring_does_not_and_keeps_the_file() {
    use wallet_screen_proofs::wallet::backup::restore::At;
    use wallet_screen_proofs::wallet::backup::restore_calls::{tick, SILENT};
    let now = nonos_libc::mk_uptime_ms();
    let opening = |since_ms| {
        let mut s = crate::restore_states::password();
        (s.restore.at, s.restore.since_ms) = (At::Opening, since_ms);
        s
    };
    let mut s = opening(now);
    assert!(!tick(&mut s) && s.restore.at == At::Opening, "in time");
    let mut s = opening(now - LIMIT_MS as i64 - 1);
    assert!(tick(&mut s));
    assert_eq!((s.restore.at, s.restore.said), (At::Password, Some(SILENT)));
    assert!(s.restore.password.is_empty() && !s.restore.file.is_empty());
    /* Left meanwhile: nothing is asked for ever, and nothing is said. */
    let mut s = opening(now - LIMIT_MS as i64 - 1);
    s.restore.close();
    assert!(tick(&mut s));
    assert_eq!((s.restore.at, s.restore.said), (At::Pick, None));
}

#[test]
fn only_an_estale_answer_is_kept_for_the_tick() {
    const CALL: &str = include_str!("../../../capsule_wallet_nonos/src/wallet/ipc/call.rs");
    assert!(CALL.contains("pub const ESTALE: i32 = -116;"));
    assert!(CALL.contains("if status == ESTALE {"));
    let failed = CALL.find("if status != 0 {").expect("a refused call");
    assert!(CALL[failed..].trim_start_matches("if status != 0 {").contains("note(status);"));
    const JOBS: &str = include_str!("../../../capsule_wallet_nonos/src/wallet/app_jobs.rs");
    assert!(JOBS.contains("let seen = crate::wallet::ipc::take_stale();"));
}
