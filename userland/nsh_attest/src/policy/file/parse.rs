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

//! Reading the fields of `nsh-client-policy/1`, every one bounded, in
//! order, with nothing trailing. Little-endian, as `nsh-enrol/1`.

use super::item::{host, key, release, Host};
use super::{MAGIC, MAX_HOSTS, VERSION};
use crate::policy::{Authority, Release, MAX_AUTHORITIES, MAX_RELEASES, MAX_REVOKED};
use alloc::vec::Vec;
use nsh_wire::keys::HYBRID_SIG_LEN;
use nsh_wire::Reader;

/// Every field of a file, before its signature is checked.
pub struct Body<'a> {
    pub fleet_id: [u8; 16],
    pub serial: u64,
    pub issued_ms: u64,
    pub authorities: Vec<Authority>,
    pub releases: Vec<Release>,
    pub revoked: Vec<[u8; 64]>,
    pub hosts: Vec<Host>,
    pub signer: Authority,
    /// The bytes the signature covers: every field before it.
    pub signed: &'a [u8],
    pub sig: &'a [u8; HYBRID_SIG_LEN],
}

/// A count as read, refused unless it is within `min..=max`.
fn count(n: Option<usize>, min: usize, max: usize) -> Option<usize> {
    n.filter(|n| (min..=max).contains(n))
}

/// The file in `b`, every field read and bounded; None for any other shape.
pub fn parse(b: &[u8]) -> Option<Body<'_>> {
    let mut r = Reader::new(b);
    r.preamble(MAGIC, VERSION).ok()?;
    let fleet_id = *r.array::<16>().ok()?;
    let (serial, issued_ms) = (r.u64().ok()?, r.u64().ok()?);
    let n = count(r.u8().ok().map(usize::from), 1, MAX_AUTHORITIES)?;
    let authorities = (0..n).map(|_| key(&mut r)).collect::<Option<_>>()?;
    let n = count(r.u8().ok().map(usize::from), 1, MAX_RELEASES)?;
    let releases = (0..n).map(|_| release(&mut r)).collect::<Option<_>>()?;
    let n = r.u32().ok().and_then(|n| usize::try_from(n).ok());
    let n = count(n, 0, MAX_REVOKED)?;
    let revoked = (0..n).map(|_| r.array::<64>().ok().copied()).collect::<Option<_>>()?;
    let n = count(r.u16().ok().map(usize::from), 0, MAX_HOSTS)?;
    let hosts = (0..n).map(|_| host(&mut r)).collect::<Option<_>>()?;
    let signer = key(&mut r)?;
    let signed = b.get(..b.len().checked_sub(r.left())?)?;
    let sig = r.array::<HYBRID_SIG_LEN>().ok()?;
    r.finish().ok()?;
    Some(Body {
        fleet_id,
        serial,
        issued_ms,
        authorities,
        releases,
        revoked,
        hosts,
        signer,
        signed,
        sig,
    })
}
