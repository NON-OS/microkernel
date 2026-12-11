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

//! The decision record of a publish ask: one line in the security audit
//! when the ask ends, naming the asker, the app, the release, the digest
//! prefix and the answer, and never the code. An enrol ask ends in the
//! record of its release root (dev_roots::record_release).

extern crate alloc;

use alloc::format;

use super::publish::digest_prefix;
use super::state::Pending;
use super::widening::Widening;
use crate::security::dev_roots::record_release;
use crate::security::{log_security_event, AuditSeverity};

/// Record how the ask `p` ended, if it is a publish or an enrol ask.
pub(super) fn record(p: &Pending, answer: &str) {
    if let Widening::Enrol { release, root, caps } = p.what {
        let app = &p.host[..p.host_len];
        record_release(app, release, &root, caps, answer, Some(p.asker));
        return;
    }
    let Widening::Publish { release, digest, .. } = p.what else {
        return;
    };
    let app = core::str::from_utf8(&p.host[..p.host_len]).unwrap_or("");
    let line = format!(
        "publish ask {} \"{}\" release {} digest {:#018x}: {}",
        p.ticket,
        app,
        release,
        digest_prefix(&digest),
        answer
    );
    let asker = Some(u64::from(p.asker));
    log_security_event("workbench.publish", AuditSeverity::Info, line, asker, None, None);
}
