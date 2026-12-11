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

//! Whether a release was vouched for on this machine: the market names
//! `LOCAL_VALIDATOR` as its validator once the person trusted the developer
//! key that signed it, rather than the marketplace operator validating it.

use nonos_market_proto::LOCAL_VALIDATOR;

/// Reads the validator of an `OP_GET_RELEASE` body: release id, manifest
/// and package hashes, url, publisher signature, arches, minimum ABI,
/// capabilities, status, note, then the validator. A body cut short is not
/// vouched for.
pub fn vouched(body: &[u8]) -> bool {
    validator(body) == Some(LOCAL_VALIDATOR.as_bytes())
}

fn validator(body: &[u8]) -> Option<&[u8]> {
    let at = skip(body, lp(body, 0)?.1, 64)?;
    let at = lp(body, lp(body, at)?.1)?.1;
    let at = skip(body, list(body, at)?, 4)?;
    let at = skip(body, list(body, at)?, 1)?;
    Some(lp(body, lp(body, at)?.1)?.0)
}

/// A length-prefixed field at `at` and where the next one starts, bounded
/// by the bytes that arrived.
fn lp(body: &[u8], at: usize) -> Option<(&[u8], usize)> {
    let start = skip(body, at, 4)?;
    let len = u32::from_le_bytes(body.get(at..start)?.try_into().ok()?);
    let end = start.checked_add(usize::try_from(len).ok()?)?;
    Some((body.get(start..end)?, end))
}

fn skip(body: &[u8], at: usize, n: usize) -> Option<usize> {
    at.checked_add(n).filter(|end| *end <= body.len())
}

/// Past a count and that many length-prefixed fields.
fn list(body: &[u8], at: usize) -> Option<usize> {
    let n = u32::from_le_bytes(body.get(at..skip(body, at, 4)?)?.try_into().ok()?);
    (0..n).try_fold(at.checked_add(4)?, |at, _| lp(body, at).map(|(_, end)| end))
}
