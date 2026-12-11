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

//! TCB Info for TDX, version 3 (Intel PCS API v4, `tdx/certification/v4/tcb`),
//! as the check reads it: the platform family, the issue window, the
//! evaluation number, the TDX module signer and attributes, the module
//! identities by major version, and the platform TCB levels in the order
//! Intel lists them, newest first.

use super::field::{advisories, grade, hex, hex_bytes, int, svns, time};
use crate::json::Node;
use crate::tdx::policy::TcbGrade;
use alloc::vec::Vec;

/// One platform TCB level.
pub struct Level {
    pub sgx: [u8; 16],
    pub pce: u16,
    pub tdx: [u8; 16],
    pub grade: TcbGrade,
    pub advisories: Vec<u32>,
}

/// One TDX module identity, `TDX_` and its major version, with its levels
/// as (minimum module ISVSVN, grade, advisory numbers).
pub struct Module {
    pub version: u8,
    pub mrsigner: [u8; 48],
    pub attributes: [u8; 8],
    pub mask: [u8; 8],
    pub levels: Vec<(u8, TcbGrade, Vec<u32>)>,
}

pub struct TcbInfo {
    pub fmspc: [u8; 6],
    pub issued: u64,
    pub next_update: u64,
    pub evaluation: u32,
    pub module: Module,
    pub identities: Vec<Module>,
    pub levels: Vec<Level>,
}

fn level(n: &Node<'_>) -> Option<Level> {
    let tcb = n.get(b"tcb")?;
    let (sgx, tdx) = (svns(tcb.get(b"sgxtcbcomponents")?)?, svns(tcb.get(b"tdxtcbcomponents")?)?);
    Some(Level { sgx, pce: int(tcb, b"pcesvn")?, tdx, grade: grade(n), advisories: advisories(n)? })
}

fn module(n: &Node<'_>, version: u8) -> Option<Module> {
    let levels = match n.get(b"tcbLevels") {
        Some(l) => l
            .items()?
            .iter()
            .map(|l| Some((int(l.get(b"tcb")?, b"isvsvn")?, grade(l), advisories(l)?)))
            .collect::<Option<_>>()?,
        None => Vec::new(),
    };
    let mrsigner = hex(n.get(b"mrsigner")?)?;
    Some(Module {
        version,
        mrsigner,
        attributes: hex(n.get(b"attributes")?)?,
        mask: hex(n.get(b"attributesMask")?)?,
        levels,
    })
}

fn identity(n: &Node<'_>) -> Option<Module> {
    let id = n.get(b"id")?.str()?;
    let [version] = hex_bytes::<1>(id.strip_prefix(b"TDX_")?)?;
    module(n, version)
}

/// The `tcbInfo` object, for TDX at version 3; None for any other shape.
pub fn read(n: &Node<'_>) -> Option<TcbInfo> {
    if n.get(b"id")?.str()? != b"TDX" || n.get(b"version")?.int()? != 3 {
        return None;
    }
    let identities =
        n.get(b"tdxModuleIdentities")?.items()?.iter().map(identity).collect::<Option<_>>()?;
    Some(TcbInfo {
        fmspc: hex(n.get(b"fmspc")?)?,
        issued: time(n.get(b"issueDate")?)?,
        next_update: time(n.get(b"nextUpdate")?)?,
        evaluation: int(n, b"tcbEvaluationDataNumber")?,
        module: module(n.get(b"tdxModule")?, 0)?,
        identities,
        levels: n.get(b"tcbLevels")?.items()?.iter().map(level).collect::<Option<_>>()?,
    })
}
