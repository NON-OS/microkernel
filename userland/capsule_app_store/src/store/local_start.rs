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

//! Enter on an app built on this machine: a `community.` listing whose
//! shown release this machine vouched for, with every gate passed, starts
//! through the Terminal by its name (nonos_terminal_start) and is never
//! fetched or installed. The window holds no ProcessSpawn; the Terminal
//! does, and answers the store service once the run is in a tab. An app
//! imported from another machine is answered first with the record of its
//! checked release, or the refusal of the check (release_start.rs).
//!
//! Pure; market_proofs holds it.

use nonos_terminal_start::{parse_reply, valid, Reply, Status};

use super::listing::Listing;

const LOCAL: &[u8] = b"community.";

pub const WAITING: &[u8] = b"asking the Terminal to start it";
pub const NO_TERMINAL: &[u8] = b"the Terminal is not running: open it, then press Enter";
pub const SILENT: &[u8] = b"the Terminal did not answer: press Enter to ask again";

/// How long an answer is awaited before the window stops saying it waits.
pub const ANSWER_MS: u64 = 10_000;

/// A request sent and the answer awaited: its sequence, the pid that owned
/// the Terminal service when it was sent, and when it was sent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pending {
    pub seq: u32,
    pub terminal: u32,
    pub sent_ms: u64,
}

/// Whether the answer to `pending` is past its time at `now_ms`.
pub fn silent(pending: Option<Pending>, now_ms: u64) -> bool {
    pending.is_some_and(|p| now_ms.saturating_sub(p.sent_ms) >= ANSWER_MS)
}

/// What Enter means for a listing, as far as the Terminal is concerned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Local<'a> {
    /// Start the app of this name in a Terminal tab.
    Start(&'a [u8]),
    /// Built and vouched for here, but a gate still fails.
    NotReady,
    /// Not an app built here: Enter does what it always did.
    Other,
}

pub fn local(l: &Listing) -> Local<'_> {
    let name = l.id.strip_prefix(LOCAL).filter(|n| valid(n));
    match (name, l.known.vouched) {
        (Some(name), true) if l.known.readiness.as_ref().is_some_and(|r| r.install_ready) => {
            Local::Start(name)
        }
        (Some(_), true) => Local::NotReady,
        _ => Local::Other,
    }
}

/// What the Terminal answered the request awaited with: a status, the
/// record of a release from another machine, or the refusal of its check.
/// None for a frame from any other sender, for another request, or no
/// frame at all.
pub fn heard(pending: Option<Pending>, sender: u32, frame: &[u8]) -> Option<Reply<'_>> {
    let p = pending.filter(|p| p.terminal == sender)?;
    parse_reply(frame, p.seq)
}

/// The Terminal answer in words.
pub fn said(status: i32) -> &'static [u8] {
    match status {
        s if s == Status::Started as i32 => b"started in a Terminal tab",
        s if s == Status::NotInstalled as i32 => {
            b"not built on this machine: build it with nonos dev build"
        }
        s if s == Status::Busy as i32 => b"every Terminal tab is busy: close one, then ask again",
        s if s == Status::Invalid as i32 => b"the Terminal refused the name",
        _ => b"the Terminal did not start it",
    }
}
