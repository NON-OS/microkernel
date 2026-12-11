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

//! `verify FILE`: a bundle checked on this machine, a line each statement,
//! then one verdict line, with the exit code of nonos-proof-verify: 0
//! verified, 1 failed, 2 could not check. A statement is verified only by a
//! proof checked here; one the bundle only carries is shown as reported,
//! never as proven.

use super::hex::encode;
use crate::host::{Host, Standing, Verified};
use crate::out::{ShellOut, Tone};

pub const VERIFIED: i32 = 0;
pub const FAILED: i32 = 1;
pub const UNCHECKED: i32 = 2;
/// The largest bundle `verify` reads.
pub const BUNDLE_MAX: usize = 64 << 20;

pub fn verify(out: &mut dyn ShellOut, host: &mut dyn Host, w: &[&[u8]]) -> i32 {
    let [_, path] = w else { return usage(out, b"usage: verify FILE") };
    let Some(bundle) = host.read_file(path, BUNDLE_MAX) else {
        return verdict(out, UNCHECKED, &[b"could not check: cannot read ", *path].concat());
    };
    let digest = encode(&nonos_hash::sha256(&bundle));
    let code = report(out, host.verify_bundle(&bundle));
    let said: &[u8] = match code {
        VERIFIED => b"verified",
        FAILED => b"not verified",
        _ => b"could not check",
    };
    verdict(out, code, &[said, b": ", *path, b" sha256 ", &digest].concat())
}

/// Each statement on its line; the exit code: verified when one at least
/// is proven and none failed, failed when any failed, else could not check.
pub(super) fn report(out: &mut dyn ShellOut, v: Verified) -> i32 {
    let list = match v {
        Verified::Checked(list) => list,
        Verified::Unchecked(why) => {
            out.writeln(&[b"could not check: ", &why[..]].concat());
            return UNCHECKED;
        }
    };
    for s in &list {
        let (tone, word): (Tone, &[u8]) = match s.standing {
            Standing::Proven => (Tone::Good, b"proven    "),
            Standing::Reported => (Tone::Quiet, b"reported  "),
            Standing::Failed => (Tone::Bad, b"failed    "),
        };
        out.styled(&[
            (tone, word),
            (Tone::Name, &s.name),
            (Tone::Quiet, b"  "),
            (Tone::Quiet, &s.detail),
        ]);
    }
    if list.iter().any(|s| s.standing == Standing::Failed) {
        FAILED
    } else if list.iter().any(|s| s.standing == Standing::Proven) {
        VERIFIED
    } else {
        UNCHECKED
    }
}

pub(super) fn verdict(out: &mut dyn ShellOut, code: i32, line: &[u8]) -> i32 {
    let tone = if code == VERIFIED { Tone::Good } else { Tone::Bad };
    out.styled(&[(tone, line)]);
    code
}

pub(super) fn usage(out: &mut dyn ShellOut, line: &[u8]) -> i32 {
    out.writeln(line);
    UNCHECKED
}
