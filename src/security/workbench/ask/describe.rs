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

use super::enrol_words::{cap_names, longest, NAMED, NONE, WORDS};
use super::publish::{digest_prefix, MAX_APP};
use super::state::Pending;
use super::widening::Widening;
use crate::security::dev_roots::root_prefix;
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::workbench::strip::{Line, LINE_MAX};

// Every cap a release root may hold has a name, and the longest enrol line
// fits the strip whole.
const _: () = {
    let mut union = 0;
    let mut i = 0;
    while i < NAMED.len() {
        union |= NAMED[i].0;
        i += 1;
    }
    assert!(union == LOCAL_CEILING && longest(MAX_APP) <= LINE_MAX);
};

/// The end of a publish line whose release carries a quote of this machine:
/// the TPM clock in it links the apps published while it stays on (ADR
/// 0003, privacy, limit 3), so the person decides with that in view.
pub(super) const QUOTED: &[u8] = b", with a TPM quote: its clock links its apps.";

// The longest publish line fits the strip whole: the name, 20 digits of
// release and 16 hex of digest, then QUOTED.
const _: () = assert!(9 + MAX_APP + 10 + 20 + 22 + 16 + QUOTED.len() <= LINE_MAX);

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
        Widening::Publish { release, digest, quoted, .. } => {
            l.text(b"Publish \"").text(&p.host[..p.host_len]).text(b"\" release ");
            l.dec(release).text(b" to the Agora, digest ").hex(digest_prefix(&digest));
            l.text(if quoted { QUOTED } else { b"." });
        }
        Widening::Enrol { release, root, caps } => {
            l.text(WORDS[0]).text(&p.host[..p.host_len]).text(WORDS[1]).dec(release);
            l.text(WORDS[2]);
            caps_shown(&mut l, caps);
            l.text(WORDS[3]).hex(root_prefix(&root));
        }
    }
    l
}

/// The caps by name, comma separated. A bit without a name was refused
/// before the ask (dev_roots::check_release); were one here, the line is
/// spoilt so the strip shows nothing rather than fewer caps.
fn caps_shown(l: &mut Line, caps: u64) {
    let Some((names, n)) = cap_names(caps) else {
        l.spoil();
        return;
    };
    if n == 0 {
        l.text(NONE);
    }
    for (i, name) in names[..n].iter().enumerate() {
        if i > 0 {
            l.text(b", ");
        }
        l.text(name);
    }
}
