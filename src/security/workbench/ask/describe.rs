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

//! The line the strip shows for an ask, worded by the kernel.

use super::publish::digest_prefix;
use super::state::Pending;
use super::widening::Widening;
use crate::security::workbench::strip::Line;

/// The most of the name of a host the strip shows.
const HOST_SHOWN: usize = 48;

/// The wording of the change by the kernel, from what it holds. The one
/// part the asker chose, the name of a host, is shown quoted as a host,
/// already held to lowercase letters, digits, '-' and '.', and cut short if
/// long.
pub(super) fn describe(p: &Pending) -> Line {
    let mut l = Line::new();
    match p.what {
        Widening::Create => {
            l.text(b"Make a new workbench.");
        }
        Widening::Grant { id, grants } => {
            l.text(b"Workbench ").dec(id).text(b": grant capabilities ").hex(grants).text(b".");
        }
        Widening::Allow { id, port } => {
            l.text(b"Workbench ").dec(id).text(b": let its programs reach port ");
            l.dec(u64::from(port)).text(b".");
        }
        Widening::Cred { id, .. } => {
            let shown = p.host_len.min(HOST_SHOWN);
            l.text(b"Workbench ").dec(id).text(b": use your git credential for the host \"");
            l.text(&p.host[..shown]);
            if shown < p.host_len {
                l.text(b"...");
            }
            l.text(b"\".");
        }
        Widening::Publish { release, digest, .. } => {
            l.text(b"Publish \"").text(&p.host[..p.host_len]).text(b"\" release ");
            l.dec(release).text(b" to the Agora, digest ").hex(digest_prefix(&digest)).text(b".");
        }
    }
    l
}
