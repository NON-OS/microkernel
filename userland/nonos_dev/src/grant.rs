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

//! What `nonos dev grant` and `nonos dev confirm` decide around the kernel:
//! which bits a phrase asks for, from the `may ask for` line alone, and the
//! line a person reads for each answer of `MkDevGrant`
//! (src/syscall/microkernel/dev_grant.rs). The code itself never passes
//! here: the kernel shows it on the console and checks it, so a program
//! cannot grant itself anything by typing.

use alloc::vec::Vec;

use crate::{Manifest, WORDS};

/// The answers of `MkDevGrant` a line is written for, as the kernel numbers
/// them (src/syscall/microkernel/errnos.rs).
pub const EPERM: i64 = -1;
pub const EAGAIN: i64 = -11;
pub const EACCES: i64 = -13;
pub const EBUSY: i64 = -16;
pub const EINVAL: i64 = -22;
pub const ENOSPC: i64 = -28;

/// The bits `phrase` asks for, when the `may ask for` line of `m` names it.
pub fn grantable(m: &Manifest, phrase: &str) -> Option<u64> {
    WORDS.iter().find(|(w, _)| *w == phrase).map(|(_, b)| *b).filter(|b| m.optional & b == *b)
}

/// The phrases `m` may ask for, in the order of the table.
pub fn asks(m: &Manifest) -> Vec<&'static str> {
    WORDS.iter().filter(|(_, b)| m.optional & b == *b).map(|(w, _)| *w).collect()
}

/// The phrases the bits a confirm answered hold, in the order of the table.
pub fn granted(bits: u64) -> Vec<&'static str> {
    WORDS.iter().filter(|(_, b)| bits & b == *b).map(|(w, _)| *w).collect()
}

/// What the kernel answer `rc` to a request means, after `nonos dev grant: `.
pub fn asked_said(rc: i64) -> Option<&'static str> {
    Some(match rc {
        0 => "the console shows a code; type nonos dev confirm CODE",
        EPERM => "the tag is not this machine's on this build; build it again",
        EINVAL => "a build tagged by this machine alone may not be granted that",
        EAGAIN => "no code could be drawn, the entropy source did not answer; ask again",
        EBUSY => {
            "another grant waits at the console, or a wrong code was typed; wait, then ask again"
        }
        EACCES => {
            "too many codes went unconfirmed since this machine started; restart it to ask again"
        }
        _ => return None,
    })
}

/// What a negative answer to a confirm means, after `nonos dev confirm: `.
pub fn confirm_refused(rc: i64) -> &'static str {
    match rc {
        ENOSPC => "the code was right, but this machine holds grants for as many apps as it may; nothing was granted",
        _ => "not the code the console showed; nothing was granted",
    }
}
