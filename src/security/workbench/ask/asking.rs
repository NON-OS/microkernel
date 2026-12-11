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

//! An ask made: checked, given its code, and shown before it stands.

use core::sync::atomic::Ordering::SeqCst;

use super::describe::describe;
use super::keys::keyboards;
use super::lifecycle::expire;
use super::state::{now_ms, Pending, Verdict, ASKING, ASKS, STANDS_MS};
use super::take::would_take;
use super::widening::{AskError, Widening};
use crate::kernel_core::init::framebuffer;
use crate::security::workbench::rule::answer::{self, EMPTY};
use crate::security::workbench::strip;

/// Ask the person for `what` on behalf of `asker`; the ticket to apply or
/// withdraw it with. `host` is the normalised name for a `Cred`, whose hash
/// is in `what`.
pub fn ask(asker: u32, what: Widening, host: &[u8]) -> Result<u64, AskError> {
    let generation = would_take(what).ok_or(AskError::Refused)?;
    // Drawn before the lock: the generator and the service registry take
    // locks of their own.
    let draw = crate::crypto::rng::random_u32_secure().map_err(|_| AskError::NoEntropy)?;
    let code = answer::code_of(draw);
    let boards = keyboards();
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    if asks.pending.is_some() {
        return Err(AskError::Busy);
    }
    if now_ms() < asks.not_before_ms {
        return Err(AskError::Wait);
    }
    let mut name = [0u8; 253];
    let n = host.len().min(name.len());
    name[..n].copy_from_slice(&host[..n]);
    let ticket = asks.next_ticket;
    let p = Pending {
        ticket,
        asker,
        what,
        generation,
        host: name,
        host_len: n,
        code,
        entry: EMPTY,
        verdict: Verdict::Asking,
        until_ms: now_ms().saturating_add(STANDS_MS),
    };
    // Shown before it stands, and drawn now rather than at the next present,
    // so a compositor that stops presenting cannot hide it; an ask the
    // screen cannot carry is refused, not left waiting for an answer nobody
    // can see.
    let Some(fb) = framebuffer::drawable() else {
        return Err(AskError::NoTrustedDisplay);
    };
    // A line the screen cannot show whole is not shown cut: the person
    // would approve words they never read.
    let line = describe(&p);
    if !line.fits(&fb) {
        return Err(AskError::NoTrustedDisplay);
    }
    strip::draw(&fb, &line, p.code, p.entry);
    drop(fb);
    asks.next_ticket = ticket + 1;
    asks.keyboards = boards;
    asks.restore = true;
    asks.pending = Some(p);
    ASKING.store(true, SeqCst);
    Ok(ticket)
}
