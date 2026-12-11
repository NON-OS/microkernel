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
//! The signed receipt of the shipped run: a RECEIPT Statement for the bonded
//! machine the run is configured with, its subject the graph hash and its
//! body the package hash, signed by the keyring and written beside the
//! package as RECEIPT.json, with every hash the signature is over.

use std::fs;

use agent_graph::hash::hex;

use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::{signed_json, Statement, RECEIPT};

/// Signs and writes the receipt, when the run names a machine.
pub fn receipt<E: Engine>(
    w: &mut Work<E>,
    graph: [u8; 32],
    package: [u8; 32],
) -> Result<(), ForgeError> {
    let Some(m) = w.cfg.machine.clone() else { return Ok(()) };
    let s = Statement {
        machine: m.id,
        kind: RECEIPT,
        subject: graph,
        seq: 0,
        body: package,
        release: m.release,
        attestation: m.attestation,
    };
    let signed = w.keyring.sign_statement(&m, &s).map_err(ForgeError::Receipt)?;
    let mut out = signed_json(&s, &signed, m.chain_id);
    out["format"] = "nonos.forge.receipt.v1".into();
    out["package"] = String::from_utf8_lossy(&hex(&package)).into();
    let bond = m.bond().map_err(ForgeError::Receipt)?;
    out["bond"] = bond.iter().map(|b| format!("{b:02x}")).collect::<String>().into();
    fs::write(w.dir.join("package/RECEIPT.json"), out.to_string())?;
    Ok(())
}
