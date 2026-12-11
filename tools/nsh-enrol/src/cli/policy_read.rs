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

//! The files and values `nsh-enrol client-policy` reads: authority public
//! keys, the releases file `nsh` reads, withdrawn enrolment lists, and
//! hosts given as `NAME=ADDR[,ADDR...]@PORT`.

use nsh_attest::policy::file::{Addr, Host};
use nsh_attest::{Authority, Release};
use nsh_enrol::files::{read, read_exact};
use nsh_enrol::hex;
use nsh_enrol::keys::PUBLIC_FILE_LEN;
use nsh_enrol::Error;
use std::net::IpAddr;

/// A public key file as `keygen` writes it: Ed25519, then ML-DSA-65.
pub fn authority_of(public: &[u8]) -> Result<Authority, Error> {
    let (ed, ml) = public.split_at_checked(32).ok_or(Error::KeyFile)?;
    let ml: [u8; 1952] = ml.try_into().map_err(|_| Error::KeyFile)?;
    Ok(Authority::new(ed.try_into().map_err(|_| Error::KeyFile)?, Box::new(ml)))
}

pub fn authority(path: &str) -> Result<Authority, Error> {
    authority_of(&read_exact::<PUBLIC_FILE_LEN>(path)?[..])
}

/// `release VERSION PCR8 PCR9 LOADER FRONT NETWORK,...|-`, one a line,
/// with `#` comments, as `nsh --releases` reads it.
pub fn releases(path: &str) -> Result<Vec<Release>, Error> {
    let text = String::from_utf8(read(path)?).map_err(|_| Error::Value("releases: not text"))?;
    let h = |s: &str| hex::array::<32>(s, "releases");
    let mut out = Vec::new();
    for line in text.lines().map(|l| l.split('#').next().unwrap_or("").trim()) {
        if line.is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        let ["release", version, pcr8, pcr9, loader, front, net] = f[..] else {
            return Err(Error::Value("releases: a line is not `release ...`"));
        };
        let network = match net {
            "-" => Vec::new(),
            n => n.split(',').map(h).collect::<Result<_, _>>()?,
        };
        let (pcr8, pcr9, loader, front) = (h(pcr8)?, h(pcr9)?, h(loader)?, h(front)?);
        out.push(Release { version: version.into(), pcr8, pcr9, loader, front, network });
    }
    Ok(out)
}

/// A file of 64-byte SHA-512 certificate digests, as `nsh --revoked-enrol`
/// reads it.
pub fn revoked(path: &str) -> Result<Vec<[u8; 64]>, Error> {
    let b = read(path)?;
    if b.is_empty() || b.len() % 64 != 0 {
        return Err(Error::Value("revoked: not a list of 64-byte digests"));
    }
    b.chunks_exact(64).map(|d| d.try_into().map_err(|_| Error::Value("revoked"))).collect()
}

/// `NAME=ADDR[,ADDR...]@PORT`; the name is lowercased.
pub fn host(spec: &str) -> Result<Host, Error> {
    let (name, rest) = spec.split_once('=').ok_or(Error::Value("host: not NAME=ADDR@PORT"))?;
    let (addrs, port) = rest.rsplit_once('@').ok_or(Error::Value("host: no @PORT"))?;
    let port = port.parse().map_err(|_| Error::Value("host: port"))?;
    let addr = |a: &str| match a.parse::<IpAddr>() {
        Ok(IpAddr::V4(v)) => Ok(Addr::V4(v.octets())),
        Ok(IpAddr::V6(v)) => Ok(Addr::V6(v.octets())),
        Err(_) => Err(Error::Value("host: an address is not IPv4 or IPv6")),
    };
    let addrs = addrs.split(',').map(addr).collect::<Result<_, _>>()?;
    Ok(Host { name: name.to_ascii_lowercase(), port, addrs })
}
