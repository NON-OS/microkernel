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

//! The descriptor's "pow-params" line, in the inner encrypted layer:
//! `pow-params v1 <seed, base64> <suggested effort> <expiry, ISO time>`.

use crate::directory::base64;
use crate::directory::lines::{arg, lines};
use crate::directory::number::decimal;
use crate::directory::time;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PowParams {
    pub seed: [u8; 32],
    pub suggested_effort: u32,
    /// When the seed stops being current, in seconds since the epoch. A
    /// cached descriptor whose seed has expired is fetched again.
    pub expires: u64,
}

/// A v1 line that does not parse, a second v1 line, or a puzzle line with no
/// type at all. Tor refuses the descriptor for each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BadPowParams;

/*
 * As Tor 0.4.9's decode_pow_params reads them (hs_descriptor.c, tor-0.4.9.17):
 * any number of "pow-params" lines, each naming its puzzle type first. A type
 * other than v1 is skipped, so a service can offer a newer puzzle beside v1
 * and still be reached by a client that solves only v1. The 0.4.8 code this
 * client was first written against allowed one line and refused a descriptor
 * with two, which would have made such a service unreachable from here. Two
 * v1 lines, a v1 line short of its three fields, or a line with no type at
 * all (its token rule is GE(1)) still refuse the descriptor.
 */

/// The puzzle a descriptor's inner layer asks for. `Ok(None)` when it asks
/// for none, or only for kinds this client does not know, which it may
/// ignore since solving is never required.
///
/// Only the header before the first introduction point counts; a line of
/// that name inside an introduction point's section is not the service's.
pub fn params(inner: &[u8]) -> Result<Option<PowParams>, BadPowParams> {
    let mut found = None;
    for line in lines(inner) {
        if line.keyword == b"introduction-point" {
            break;
        }
        if line.keyword != b"pow-params" {
            continue;
        }
        match arg(line.rest, 0) {
            None => return Err(BadPowParams),
            Some(b"v1") => {}
            Some(_) => continue,
        }
        if found.is_some() {
            return Err(BadPowParams);
        }
        found = Some(v1(line.rest).ok_or(BadPowParams)?);
    }
    Ok(found)
}

fn v1(rest: &[u8]) -> Option<PowParams> {
    let seed: [u8; 32] = base64::decode(arg(rest, 1)?)?.try_into().ok()?;
    let effort = decimal(arg(rest, 2)?)?;
    let suggested_effort = u32::try_from(effort).ok()?;
    let expires = iso_time(arg(rest, 3)?)?;
    Some(PowParams { seed, suggested_effort, expires })
}

/// `YYYY-MM-DDTHH:MM:SS`, the form parse_iso_time_nospace reads. The
/// directory parser takes the same fields with a space in place of the T.
fn iso_time(text: &[u8]) -> Option<u64> {
    if text.len() != 19 || text[10] != b'T' {
        return None;
    }
    let mut spaced = [0u8; 19];
    spaced.copy_from_slice(text);
    spaced[10] = b' ';
    time::parse(&spaced)
}
