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
//! A signed Statement written out for whoever checks it: its fields, and
//! every hash its signature is over, as hex.

use serde_json::{json, Value};

use super::statement::{keccak, Signed, Statement, STATEMENT_TYPE};

fn h(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A signed Statement as JSON, with every hash its signature is over.
pub fn signed_json(s: &Statement, signed: &Signed, chain_id: u64) -> Value {
    json!({
        "statement": {
            "machineId": h(&s.machine), "kind": s.kind, "subject": h(&s.subject), "seq": s.seq,
            "body": h(&s.body), "release": h(&s.release), "attestation": s.attestation,
        },
        "typehash": h(&keccak(STATEMENT_TYPE.as_bytes())),
        "chainId": chain_id,
        "domainSeparator": h(&signed.domain_separator),
        "structHash": h(&signed.struct_hash),
        "digest": h(&signed.digest),
        "signer": h(&signed.signer),
        "signature": h(&signed.signature),
    })
}
