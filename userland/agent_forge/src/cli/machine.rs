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
//! The bonded machine a run signs its receipt for, from `--machine <id>
//! --release <imageId> --attestation <n> --chain <id> [--bond <address>]`,
//! and the host stand-in for the keyring (HostKeyring, which pays nothing)
//! holding its operator key, from `--operator <file>`:
//! a file of 64 hex digits, kept outside any repository.

use std::fs;

use agent_graph::hash::unhex;

use super::args::Args;
use crate::purse::{HostKeyring, Machine};

/// `N` bytes from `2N` hex digits, or why `what` is not that.
pub fn bytes<const N: usize>(text: &str, what: &str) -> Result<[u8; N], String> {
    let t = text.trim();
    let mut out = [0u8; N];
    if t.len() != 2 * N || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{what} is {} hex digits", 2 * N));
    }
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&t[2 * i..2 * i + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// The machine, when `--machine` names one; then the rest are needed too.
pub fn machine(a: &Args) -> Result<Option<Machine>, String> {
    let Some(id) = a.get("machine") else { return Ok(None) };
    let number = |f: &str| a.need(f)?.parse::<u64>().map_err(|_| format!("--{f} is a number"));
    Ok(Some(Machine {
        id: bytes(id, "--machine")?,
        release: unhex(a.need("release")?.as_bytes()).ok_or("--release is 64 hex digits")?,
        attestation: u32::try_from(number("attestation")?).map_err(|e| e.to_string())?,
        chain_id: number("chain")?,
        contract: a.get("bond").map(|b| bytes(b, "--bond")).transpose()?,
    }))
}

pub fn keyring(a: &Args) -> Result<HostKeyring, String> {
    let operator = match a.get("operator") {
        Some(f) => Some(bytes(&fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?, f)?),
        None => None,
    };
    Ok(HostKeyring { operator, ..HostKeyring::default() })
}
