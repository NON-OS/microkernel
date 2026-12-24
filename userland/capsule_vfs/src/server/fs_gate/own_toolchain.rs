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

//! What a run of a tree with a bundle reaches beside its root (ADR 0024,
//! the table page, the rule of the rooted gate; the clients page, the
//! signed files): asked only when `within` refuses, so it widens a root
//! and never narrows one. The bundle comes from the root the kernel
//! answers, never from the request. Every answer is a read: the read-only
//! gate still refuses a write under `/toolchains`, and `/capsules` is a
//! read-only root. Pure.

use alloc::format;
use alloc::string::String;

use super::super::paths::named;
use super::super::read_only::open_writes;
use super::inside;
use crate::protocol::{OP_DIRSTAT, OP_LIST, OP_OPEN, OP_STAT};
use crate::store::owned::{START_TREES, TREES};
use crate::store::toolchains::TOOLCHAINS;

/// The prefix of the signed files of a start table row Q in `/capsules`.
const SIGNED_PREFIX: &str = "/capsules/tc-";
/// The three files of a row, after its name.
const SIGNED: [&str; 3] = [".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin"];

/// Whether a caller held to `root` may make `op` with payload `rest` (past
/// the caller pid) by the bundle of its tree, as `TREES` holds them.
pub fn own_toolchain(
    op: u16,
    rest: &[u8],
    root: &str,
    normalize: impl Fn(&str) -> Option<String>,
) -> bool {
    own_with(op, rest, root, normalize, &TREES)
}

/// `own_toolchain` against `trees`, each tool tree beside its bundle: the
/// tree of `root` has a bundle B; the op names one path, which normalizes;
/// it is a stat, list, directory total or an open that writes nothing (a
/// flags word that cannot be read writes); and the path is `/toolchains`
/// for a stat, `/toolchains/B` or below it, or for a stat or open exactly
/// a signed file of a row whose tree has bundle B.
pub fn own_with(
    op: u16,
    rest: &[u8],
    root: &str,
    normalize: impl Fn(&str) -> Option<String>,
    trees: &[(&str, Option<&str>)],
) -> bool {
    let Some(bundle) = trees.iter().find_map(|(t, b)| b.filter(|_| inside(t, root))) else {
        return false;
    };
    let [Some(raw), None] = named(op, rest) else { return false };
    let Some(path) = core::str::from_utf8(raw).ok().and_then(normalize) else { return false };
    let read = match op {
        OP_STAT | OP_LIST | OP_DIRSTAT => true,
        OP_OPEN => !open_writes(rest),
        _ => false,
    };
    if !read {
        return false;
    }
    if path == TOOLCHAINS {
        return op == OP_STAT;
    }
    inside(&format!("{TOOLCHAINS}/{bundle}"), &path)
        || ((op == OP_STAT || op == OP_OPEN) && signed_of(&path, bundle, trees))
}

/// Whether `path` is exactly `/capsules/tc-Q` and one of the `SIGNED`
/// names, for a row Q whose tree `START_TREES/Q` has `bundle`.
fn signed_of(path: &str, bundle: &str, trees: &[(&str, Option<&str>)]) -> bool {
    let Some(file) = path.strip_prefix(SIGNED_PREFIX) else { return false };
    SIGNED.iter().filter_map(|end| file.strip_suffix(end)).any(|row| {
        let tree = format!("{START_TREES}/{row}");
        !row.is_empty()
            && !row.contains('/')
            && trees.iter().any(|(t, b)| *t == tree && *b == Some(bundle))
    })
}
