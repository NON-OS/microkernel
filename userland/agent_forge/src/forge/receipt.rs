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
use serde_json::json;

use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::{keccak, Statement, RECEIPT, STATEMENT_TYPE};

fn h(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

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
    let out = json!({
        "format": "nonos.forge.receipt.v1",
        "statement": {
            "machineId": h(&s.machine), "kind": s.kind, "subject": h(&s.subject), "seq": s.seq,
            "body": h(&s.body), "release": h(&s.release), "attestation": s.attestation,
        },
        "typehash": h(&keccak(STATEMENT_TYPE.as_bytes())),
        "chainId": m.chain_id,
        "domainSeparator": h(&signed.domain_separator),
        "structHash": h(&signed.struct_hash),
        "digest": h(&signed.digest),
        "signer": h(&signed.signer),
        "signature": h(&signed.signature),
        "package": String::from_utf8_lossy(&hex(&package)),
    });
    fs::write(w.dir.join("package/RECEIPT.json"), out.to_string())?;
    Ok(())
}
