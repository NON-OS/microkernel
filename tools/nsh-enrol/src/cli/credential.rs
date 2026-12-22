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

//! `nsh-enrol credential` and `nsh-enrol activated`: the registrar step of
//! enrolment (docs/nsh/nsh-v1-ek.md).
//!
//! ```text
//! nsh-enrol credential --ek-public F --ek-cert F [--ek-ca F ...]
//!     --ak-public F --out DIR
//! nsh-enrol activated --expect F --answer F
//! ```
//!
//! `credential` checks the EK certificate to a pinned TPM vendor root and
//! writes, into a new directory, `credential.blob` and `credential.secret`
//! for the machine to activate, and `credential.expect` for the operator.
//! `activated` prints the AK, x then y in hex, only when the answer of the
//! machine is the credential; `body` takes the same two files and makes
//! the same judgement.

use super::args::Args;
use nsh_enrol::files::{read, write_new};
use nsh_enrol::{hex, rand, Ek, Error};

pub fn make(a: &Args) -> Result<(), Error> {
    let cas = a.all("ek-ca").into_iter().map(read).collect::<Result<Vec<_>, _>>()?;
    let cas: Vec<&[u8]> = cas.iter().map(Vec::as_slice).collect();
    let (area, cert) = (read(a.one("ek-public")?)?, read(a.one("ek-cert")?)?);
    let ek = Ek { area: &area, cert: &cert, cas: &cas, roots: &nsh_ek::ROOTS };
    let (mut cred, mut random) = ([0u8; 32], [0u8; 64]);
    if !rand::fill(&mut cred) || !rand::fill(&mut random) {
        return Err(Error::Randomness);
    }
    let made = nsh_enrol::credential(&ek, &read(a.one("ak-public")?)?, &cred, &random);
    nsh_enrol::keys::wipe(&mut cred);
    let made = made?;
    let dir = std::path::Path::new(a.one("out")?);
    std::fs::create_dir(dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    let path = |n: &str| dir.join(n).to_string_lossy().into_owned();
    write_new(&path("credential.blob"), &made.blob, 0o644)?;
    write_new(&path("credential.secret"), &made.secret, 0o644)?;
    write_new(&path("credential.expect"), &made.expect, 0o600)?;
    println!("EK under {}; credential made for AK {}", made.root, hex::of(&made.ak.point));
    Ok(())
}

pub fn activated(a: &Args) -> Result<(), Error> {
    let point = nsh_enrol::activated(&read(a.one("expect")?)?, &read(a.one("answer")?)?)?;
    println!("{}", hex::of(&point));
    Ok(())
}
