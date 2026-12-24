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

//! What a starter held to no root reaches in a tool tree with a bundle
//! (ADR 0024, the work page, `starter_work`): the work it lays for a root
//! start before the call, and takes back after the run. Asked only when
//! `tool_reaches` refuses, so it widens the tool gate for that one caller
//! and narrows nothing. The pid is the sender vfs stamps on the request,
//! never a pid of the payload, and a sender 0 or a caller with a root gets
//! nothing. Pure: `root_ask.rs` asks the kernel whether the caller has a root.

use alloc::format;
use alloc::string::String;

use super::super::paths::named;
use super::super::rooted::inside;
use crate::protocol::{
    OP_COPY, OP_DIRSTAT, OP_LIST, OP_MKDIR, OP_OPEN, OP_RENAME, OP_RMDIR, OP_STAT, OP_TRUNCATE,
    OP_UNLINK,
};
use crate::store::owned::{work_root, TREES};

/// Whether a request `op` with `payload` (caller pid first) from `sender`
/// is served by `starter_work`, the trees as `TREES` holds them.
/// `unrooted` says the kernel holds the caller to no root, asked last.
pub fn starter_served(
    op: u16,
    payload: &[u8],
    sender: u32,
    normalize: impl Fn(&str) -> Option<String>,
    unrooted: impl FnOnce() -> bool,
) -> bool {
    starter_with(op, payload, sender, normalize, unrooted, &TREES)
}

/// `starter_served` against `trees`, each tool tree beside its bundle. The
/// pid of the payload decides nothing: the root a path names must carry
/// the pid of the sender itself, and no work root names pid 0, so the
/// client of the kernel acting for a starter gets nothing.
pub fn starter_with(
    op: u16,
    payload: &[u8],
    sender: u32,
    normalize: impl Fn(&str) -> Option<String>,
    unrooted: impl FnOnce() -> bool,
    trees: &[(&str, Option<&str>)],
) -> bool {
    let Some(rest) = payload.get(4..) else { return false };
    starter_reaches(op, rest, sender, normalize, trees) && unrooted()
}

/// Whether starter `pid` may make `op` with payload `rest` (past the
/// caller pid): each path it must name present, normalized, and at or
/// below a work root of `pid` (owned `work_root.rs`). Below that root, a
/// mkdir of the root itself or of a path at or below its `work`; a removal
/// of anything at or below the root; an open, stat, list, directory total
/// or truncate at or below `work`; a rename or copy with both paths at or
/// below one `work`. Every other op, a link op among them, is refused.
fn starter_reaches(
    op: u16,
    rest: &[u8],
    pid: u32,
    normalize: impl Fn(&str) -> Option<String>,
    trees: &[(&str, Option<&str>)],
) -> bool {
    let want = match op {
        OP_RENAME | OP_COPY => 2,
        OP_MKDIR | OP_UNLINK | OP_RMDIR | OP_OPEN | OP_STAT | OP_LIST | OP_DIRSTAT
        | OP_TRUNCATE => 1,
        _ => return false,
    };
    let mut works: [Option<(String, String)>; 2] = [None, None];
    let mut count = 0usize;
    for (slot, raw) in works.iter_mut().zip(named(op, rest)) {
        let Some(raw) = raw else { continue };
        let Some(path) = core::str::from_utf8(raw).ok().and_then(&normalize) else {
            return false;
        };
        let Some(root) = work_root(&path, trees).filter(|r| r.pid == pid) else { return false };
        let work = format!("{}/work", root.root);
        let allowed = match op {
            OP_MKDIR => path == root.root || inside(&work, &path),
            OP_UNLINK | OP_RMDIR => true,
            _ => inside(&work, &path),
        };
        if !allowed {
            return false;
        }
        *slot = Some((work, path));
        count = count.saturating_add(1);
    }
    let [first, second] = &works;
    let one_work = match (first, second) {
        (Some((a, _)), Some((b, _))) => a == b,
        _ => want == 1,
    };
    count == want && one_work
}
