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

//! Writing the signed bytes of `nsh-client-policy/1`, the inverse of the
//! parser. The signer appends the hybrid signature over
//! `labelled(Label::ClientPolicy, body)`. Lists are written in the order
//! given; `open` refuses any that is not strictly ascending.

use super::item::{Addr, Host};
use super::{MAGIC, VERSION};
use crate::policy::{Authority, Release};
use alloc::vec::Vec;

fn key(out: &mut Vec<u8>, a: &Authority) {
    out.extend_from_slice(&a.ed);
    out.extend_from_slice(&a.ml[..]);
}

/// A length or count in the `N` bytes of its field; None when it does not
/// fit.
fn field<const N: usize>(out: &mut Vec<u8>, n: usize) -> Option<()> {
    let le = u64::try_from(n).ok()?.to_le_bytes();
    if le[N..].iter().any(|b| *b != 0) {
        return None;
    }
    out.extend_from_slice(&le[..N]);
    Some(())
}

/// What a policy file says, before it is signed.
pub struct Contents<'a> {
    /// The fleet, never all zero.
    pub fleet_id: [u8; 16],
    /// Higher than every file the fleet issued before.
    pub serial: u64,
    /// Unix milliseconds at signing.
    pub issued_ms: u64,
    /// Enrolment authorities, ascending by key id.
    pub authorities: &'a [Authority],
    /// Accepted releases.
    pub releases: &'a [Release],
    /// Withdrawn enrolments, SHA-512 of each certificate, ascending.
    pub revoked: &'a [[u8; 64]],
    /// Hosts, ascending by name.
    pub hosts: &'a [Host],
    /// The policy key that signs the file.
    pub signer: &'a Authority,
}

fn release(o: &mut Vec<u8>, r: &Release) -> Option<()> {
    field::<1>(o, r.version.len())?;
    o.extend_from_slice(r.version.as_bytes());
    for v in [&r.pcr8, &r.pcr9, &r.loader, &r.front] {
        o.extend_from_slice(v);
    }
    field::<1>(o, r.network.len())?;
    r.network.iter().for_each(|m| o.extend_from_slice(m));
    Some(())
}

fn host(o: &mut Vec<u8>, h: &Host) -> Option<()> {
    field::<1>(o, h.name.len())?;
    o.extend_from_slice(h.name.as_bytes());
    o.extend_from_slice(&h.port.to_le_bytes());
    field::<1>(o, h.addrs.len())?;
    for a in &h.addrs {
        match a {
            Addr::V4(v) => o.extend_from_slice(&[&[4u8][..], &v[..]].concat()),
            Addr::V6(v) => o.extend_from_slice(&[&[6u8][..], &v[..]].concat()),
        }
    }
    Some(())
}

/// The fields before the signature, or None when a length or count does
/// not fit its field. Other limits belong to the reader: `open` refuses a file
/// that breaks one.
pub fn encode_body(c: &Contents<'_>) -> Option<Vec<u8>> {
    let mut o = Vec::new();
    o.extend_from_slice(MAGIC);
    o.extend_from_slice(&VERSION.to_le_bytes());
    o.extend_from_slice(&[0, 0]);
    o.extend_from_slice(&c.fleet_id);
    o.extend_from_slice(&c.serial.to_le_bytes());
    o.extend_from_slice(&c.issued_ms.to_le_bytes());
    field::<1>(&mut o, c.authorities.len())?;
    c.authorities.iter().for_each(|a| key(&mut o, a));
    field::<1>(&mut o, c.releases.len())?;
    c.releases.iter().try_for_each(|r| release(&mut o, r))?;
    field::<4>(&mut o, c.revoked.len())?;
    c.revoked.iter().for_each(|d| o.extend_from_slice(d));
    field::<2>(&mut o, c.hosts.len())?;
    c.hosts.iter().try_for_each(|h| host(&mut o, h))?;
    key(&mut o, c.signer);
    Some(o)
}
