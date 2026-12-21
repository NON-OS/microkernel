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

// The image of a launcher in a mapping and each record at its kernel bound
// only with the staged load of the kernel (ADR 0004); without it the read of
// main, as it was (artifacts_unstaged.rs).
#[cfg(feature = "nonos-staged-load")]
mod artifacts;
#[cfg(not(feature = "nonos-staged-load"))]
#[path = "load_by_name/artifacts_unstaged.rs"]
mod artifacts;
#[cfg(feature = "nonos-staged-load")]
mod mapped;
mod open;
mod own_caps;

use alloc::vec::Vec;

use nonos_libc::mk_getpid;
use nonos_libc::slice::spawn::capsule_load;

use crate::protocol::{encode_response, Request, EINVAL};
use crate::server::gate::{launcher, Sender};
use crate::server::load_budget::LoadBudget;
use artifacts::Artifacts;

// Request payload: requested_caps(8) | name_len(1) | name | args.
//
// The caller hands us a store name, not the bytes: we read
// /capsules/<name>.{elf,nonos_id_cert.bin,manifest.bin,zk_trailer.bin} and pass
// them to the load syscall, which runs the full trust chain. A requested_caps
// of 0 asks for the set of the manifest (own_caps.rs); the kernel refuses any
// request beyond the manifest. `sender` is the kernel-attested sender
// (`mk_ipc_recv_from_at`), never a payload field. Its pid becomes the parent of
// the child, so the kernel bounds the child by the capabilities of the sender,
// not those of this installer, and the sender can `mk_wait`/`mk_kill` the child
// it asked for. A sender that is not a launcher is read for by length and under
// `budget` (open.rs), so it cannot make this installer read without bound.
pub fn load_by_name(req: Request<'_>, sender: Sender, budget: &mut LoadBudget) -> Vec<u8> {
    let p = req.payload;
    if p.len() < 9 {
        return encode_response(req.seq, EINVAL, &[]);
    }
    let caps = u64::from_le_bytes([p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]]);
    let name_len = p[8] as usize;
    let Some(name_end) = 9usize.checked_add(name_len) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    if p.len() < name_end {
        return encode_response(req.seq, EINVAL, &[]);
    }
    let name = &p[9..name_end];
    let args = &p[name_end..];
    if !valid_name(name) {
        return encode_response(req.seq, EINVAL, &[]);
    }
    let read = if launcher(sender) {
        Artifacts::read(mk_getpid(), name).ok_or(EINVAL)
    } else {
        open::read_open(mk_getpid(), name, budget)
    };
    let artifacts = match read {
        Ok(artifacts) => artifacts,
        Err(errno) => return encode_response(req.seq, errno, &[]),
    };
    let Some(caps) = own_caps::asked(caps, &artifacts.manifest) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let rc = capsule_load(&artifacts.signed(), caps, args, sender.pid);
    if rc < 0 {
        return encode_response(req.seq, rc as i32, &[]);
    }
    encode_response(req.seq, 0, &(rc as u32).to_le_bytes())
}

pub(super) fn valid_name(name: &[u8]) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
