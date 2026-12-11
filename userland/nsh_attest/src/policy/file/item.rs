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

//! Reading one item of `nsh-client-policy/1`: a hybrid key, a release, or
//! a host with its addresses. Each read is bounded; None for any other
//! shape.

use super::{MAX_ADDRS, MAX_VERSION_LEN};
use crate::policy::{Authority, Release, MAX_NETWORK};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use nsh_wire::keys::{ED_PUBLIC_LEN, ML_PUBLIC_LEN};
use nsh_wire::Reader;

/// A host address: IPv4 or IPv6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Addr {
    V4([u8; 4]),
    V6([u8; 16]),
}

/// A fleet host as the policy file names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// Lowercase, in host name shape, as the enrolment names it.
    pub name: String,
    /// The TCP port nsh/1 answers on; never 0.
    pub port: u16,
    /// One to `MAX_ADDRS` addresses, dialled in order.
    pub addrs: Vec<Addr>,
}

/// A hybrid public key: Ed25519, then ML-DSA-65.
pub(super) fn key(r: &mut Reader<'_>) -> Option<Authority> {
    let ed = *r.array::<ED_PUBLIC_LEN>().ok()?;
    let ml = Box::new(*r.array::<ML_PUBLIC_LEN>().ok()?);
    Some(Authority::new(ed, ml))
}

/// A release: printable version, four measurements, and at most
/// `MAX_NETWORK` network-stack measurements.
pub(super) fn release(r: &mut Reader<'_>) -> Option<Release> {
    let version = r.bytes8(1, MAX_VERSION_LEN).ok()?;
    if !version.iter().all(|c| c.is_ascii_graphic()) {
        return None;
    }
    let version = String::from_utf8(version.to_vec()).ok()?;
    let (pcr8, pcr9) = (*r.array::<32>().ok()?, *r.array::<32>().ok()?);
    let (loader, front) = (*r.array::<32>().ok()?, *r.array::<32>().ok()?);
    let n = usize::from(r.u8().ok()?);
    if n > MAX_NETWORK {
        return None;
    }
    let network = (0..n).map(|_| r.array::<32>().ok().copied()).collect::<Option<_>>()?;
    Some(Release { version, pcr8, pcr9, loader, front, network })
}

/// A host: a lowercase host name, a port that is not 0, and one to
/// `MAX_ADDRS` addresses of family 4 or 6.
pub(super) fn host(r: &mut Reader<'_>) -> Option<Host> {
    let name = r.bytes8(1, 253).ok()?;
    nsh_wire::names::host(name).ok()?;
    if name.iter().any(|c| c.is_ascii_uppercase()) {
        return None;
    }
    let port = r.u16().ok()?;
    let n = usize::from(r.u8().ok()?);
    if port == 0 || n == 0 || n > MAX_ADDRS {
        return None;
    }
    let addr = |r: &mut Reader<'_>| match r.u8().ok()? {
        4 => Some(Addr::V4(*r.array().ok()?)),
        6 => Some(Addr::V6(*r.array().ok()?)),
        _ => None,
    };
    let addrs = (0..n).map(|_| addr(r)).collect::<Option<_>>()?;
    Some(Host { name: String::from_utf8(name.to_vec()).ok()?, port, addrs })
}
