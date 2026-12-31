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

//! The one open account of the pool at tree depth 26, and what it held
//! when it was last read. A sync holds the session for as long as it reads;
//! the state is answered from the copy kept here, so it never waits.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use shield_pool_wallet::Session;
use shield_wire::{Values, POOL_BUSY as BUSY};

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// The state, and what reached the account.
static SEEN: Mutex<Option<(String, String)>> = Mutex::new(None);
/// A lock asked while a job held the session.
static LOCKED: AtomicBool = AtomicBool::new(false);
/// One test at a time opens the one session.
#[cfg(test)]
pub(crate) static GATE: Mutex<()> = Mutex::new(());

/// What a job a lock stopped answers.
pub(super) const SHUT: &str = "The shield was locked.";

/// Runs `work` on the open session; refused when none is open. A lock
/// that came while `work` ran drops the session here, and the work with it.
pub(super) fn with<T>(work: impl FnOnce(&mut Session) -> Result<T, String>) -> Result<T, String> {
    let mut slot = SESSION.lock().map_err(|_| String::from(BUSY))?;
    let session = slot.as_mut().ok_or("Open the pool account from the wallet first.")?;
    let done = work(session);
    if LOCKED.swap(false, Ordering::SeqCst) {
        *slot = None;
        forget();
        return Err(String::from(SHUT));
    }
    done
}

/// Whether a lock waits for the job that holds the session, so that job
/// asks nothing more.
pub(super) fn locked() -> bool {
    LOCKED.load(Ordering::SeqCst)
}

/// Opens `session` in place of the one held, unless a job holds it.
pub(super) fn open(session: Session) -> Result<Values, String> {
    let mut slot = SESSION.try_lock().map_err(|_| String::from(BUSY))?;
    forget();
    let v = remember(&session, false)?;
    *slot = Some(session);
    Ok(v)
}

fn forget() {
    super::pool_calls::clear();
    super::pool_units::clear();
    if let Ok(mut seen) = SEEN.lock() {
        *seen = None;
    }
}

/// Keeps what `session` holds now, for the state to answer.
pub(super) fn remember(session: &Session, read: bool) -> Result<Values, String> {
    let v = super::pool_state::values(session, read)?;
    let got = if read { super::pool_received::values(session) } else { Values::new() };
    let got = String::from(got.text());
    *SEEN.lock().map_err(|_| String::from(BUSY))? = Some((String::from(v.text()), got));
    Ok(v)
}

/// What was last kept, or none when no account is open.
pub(super) fn seen() -> Result<Option<String>, String> {
    Ok(SEEN.lock().map_err(|_| String::from(BUSY))?.as_ref().map(|s| s.0.clone()))
}

/// What reached the open account, as of the last read, or none when no
/// account is open.
pub(super) fn received() -> Result<Option<String>, String> {
    Ok(SEEN.lock().map_err(|_| String::from(BUSY))?.as_ref().map(|s| s.1.clone()))
}

/// Drops the keys, the view and the calls. A job that holds the session
/// loses it when its work on it returns.
pub(super) fn close() {
    forget();
    match SESSION.try_lock() {
        Ok(mut slot) => *slot = None,
        Err(_) => LOCKED.store(true, Ordering::SeqCst),
    }
}
