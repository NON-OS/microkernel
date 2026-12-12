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

//! What op 14 decides about a sealed list, pure: the seal compared in all
//! of its 32 bytes in constant time, then the layout (sealed_rule.rs), then
//! room and clash against the table, then every root placed or none. It
//! names only sibling files, so kernel_proofs runs it on the host with a
//! seal of its own; restore.rs gives it the seal of the kernel.

use super::release_rule::{Pin, MAX_RELEASE};
use super::sealed_rule::{decode, Kept, BODY_LEN};
use super::table::Table;

/// The bytes of a seal, the HMAC-SHA256 after the body.
pub(super) const SEAL_LEN: usize = 32;

/// Why a list loads none of its roots, as the audit line says it.
pub(super) const BAD_SEAL: &str = "its seal or its layout does not check";
pub(super) const NO_ROOM: &str = "a root is already held, or the table has no room";
pub(super) const NOT_PLACED: &str = "a root could not be placed, so none was kept";

/// The answer each restored root is recorded under (release_record.rs).
pub(super) const RESTORED: &str = "restored";

/// Whether `got` is the seal `want`: every byte read and compared,
/// whatever differs first, so the time taken tells nothing of where. Taken
/// as an iterator so the proofs count the bytes read.
pub(super) fn seal_matches<'a>(
    want: &[u8; SEAL_LEN],
    got: impl ExactSizeIterator<Item = &'a u8>,
) -> bool {
    if got.len() != SEAL_LEN {
        return false;
    }
    want.iter().zip(got).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Load `list`, body then seal, into `table` when its seal is `want`, its
/// layout checks under `ceiling` and `app_ok`, no root is held already and
/// the table has room for every one; otherwise the reason, and the table
/// as it was.
pub(super) fn load(
    table: &mut Table,
    list: &[u8],
    want: &[u8; SEAL_LEN],
    ceiling: u64,
    app_ok: fn(&[u8]) -> bool,
) -> Result<Kept, &'static str> {
    if list.len() != BODY_LEN + SEAL_LEN || !seal_matches(want, list[BODY_LEN..].iter()) {
        return Err(BAD_SEAL);
    }
    let kept = decode(&list[..BODY_LEN], ceiling, app_ok).ok_or(BAD_SEAL)?;
    let roots = &kept.roots[..kept.n];
    let free = table.roots.iter().filter(|s| !s.used).count();
    let release_room = MAX_RELEASE.saturating_sub(table.releases());
    let clash = roots.iter().any(|(r, _)| table.find(r).is_some());
    if clash || free < roots.len() || release_room < roots.len() {
        return Err(NO_ROOM);
    }
    place_all(table, roots)?;
    Ok(kept)
}

/// Every root of `roots` placed in `table`, or, at the first the table
/// refuses, those placed before it taken out again and NOT_PLACED.
pub(super) fn place_all(table: &mut Table, roots: &[([u8; 32], Pin)]) -> Result<(), &'static str> {
    for (i, (root, pin)) in roots.iter().enumerate() {
        if table.insert_pinned(*root, *pin).is_err() {
            for (placed, _) in &roots[..i] {
                table.remove_pinned(placed);
            }
            return Err(NOT_PLACED);
        }
    }
    Ok(())
}

/// `record` called once for each root `kept` restored, in the order of the
/// list, with its app, release, root and caps.
pub(super) fn each_restored(kept: &Kept, mut record: impl FnMut(&[u8], u64, &[u8; 32], u64)) {
    for (root, pin) in &kept.roots[..kept.n] {
        record(pin.app(), pin.release, root, pin.caps);
    }
}
