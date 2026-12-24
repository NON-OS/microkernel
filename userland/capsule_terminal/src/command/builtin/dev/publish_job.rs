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
//! The wait of `nonos dev publish` while the person answers on the kernel
//! strip: the keyring polled about twice a second for up to 70 s, then the
//! sealed index handed to the market (OP_PUBLISH_LOCAL). Ctrl+C or the end
//! of the wait leaves nothing signed.

use alloc::format;
use alloc::string::String;

use nonos_dev_listing::{key_id, APP_PREFIX};
use nonos_devkey::Answer;
use nonos_libc::mk_time_millis;
use nonos_market_proto::{ReplyError, OP_PUBLISH_LOCAL};

use super::super::market::call as market;
use super::super::market::Failure;
use super::publish_quote::{list, Kept};
use super::publish_said::{said, HELD_THIS_BOOT};
use crate::command::output::Output;
use crate::jobs::JobProgress;

const POLL_MS: i64 = 500;
const WAIT_MS: i64 = 70_000;

pub struct PublishJob {
    name: String,
    key: [u8; 32],
    ticket: u64,
    kept: Option<Kept>,
    since: i64,
    next: i64,
}

impl PublishJob {
    pub(super) fn new(name: &str, key: [u8; 32], ticket: u64, kept: Option<Kept>) -> Self {
        let now = mk_time_millis();
        let name = String::from(name);
        Self { name, key, ticket, kept, since: now, next: now + POLL_MS }
    }

    pub fn step_once(&mut self, out: &mut Output<'_>) -> JobProgress {
        let now = mk_time_millis();
        if now < self.next {
            return JobProgress::Running;
        }
        self.next = now + POLL_MS;
        let name = &self.name;
        match super::devkey::poll(self.ticket) {
            Ok(Answer::Pending(_)) if now - self.since > WAIT_MS => {
                let _ = super::devkey::withdraw(self.ticket);
                let line = format!(
                    "nonos dev publish: no answer on the strip; nothing of {name} was signed"
                );
                out.writeln(line.as_bytes());
                JobProgress::Done(1)
            }
            Ok(Answer::Pending(_)) => JobProgress::Running,
            Ok(Answer::Sealed(index)) => {
                JobProgress::Done(list(out, name, &self.key, &index, self.kept.as_ref()))
            }
            Err(rc) => {
                let why = match rc {
                    -13 => "declined on the strip",
                    -2 => "the ask on the strip lapsed",
                    _ => "the keyring refused it",
                };
                out.writeln(
                    format!("nonos dev publish: {why}; nothing of {name} was signed").as_bytes(),
                );
                JobProgress::Done(1)
            }
        }
    }

    /// Ctrl+C: the wait ends and the ask is taken back off the strip.
    pub fn stopped(&self, out: &mut Output<'_>) {
        let _ = super::devkey::withdraw(self.ticket);
        let line = format!("nonos dev publish: stopped; nothing of {} was signed", self.name);
        out.writeln(line.as_bytes());
    }
}

/// The sealed index handed to the market, and the line saying how it went.
pub(super) fn listed(out: &mut Output<'_>, name: &str, key: &[u8; 32], index: &[u8]) -> i32 {
    let kept = match market(OP_PUBLISH_LOCAL, index) {
        Ok(_) => true,
        Err(Failure::Reply(ReplyError::Status(HELD_THIS_BOOT))) => false,
        Err(why) => {
            why.say(out, "the market keeps no such listing");
            return 1;
        }
    };
    let id: String = key_id(key)[..8].iter().map(|b| format!("{b:02x}")).collect();
    let line = format!(
        "published {APP_PREFIX}{name} under Community, key {id}...; \
         approve the key in the Marketplace window to install it"
    );
    out.writeln(said(&line, kept).as_bytes());
    0
}
