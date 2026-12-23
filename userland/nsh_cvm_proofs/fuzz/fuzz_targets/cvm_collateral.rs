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

//! The collateral readers on any bytes. A JSON document read is within
//! the document cap; a TCB Info or QE Identity body read keeps its levels
//! within the input; the certificates of a PEM chain lie within it. And a
//! document that opens under the recorded TCB chain, the recorded Intel
//! root list and a time inside their windows carries, byte for byte, the
//! signed body of a recorded file: nothing else is signed under the root.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nsh_cvm::json::{parse, MAX_DOC};
use nsh_cvm::tdx::pem;
use nsh_cvm::tdx::tcb::{open, open_qe, read_qe_identity, read_tcb_info};

const TCB_V4: &[u8] = include_bytes!("../../vectors/tdx/collateral/tcb-B0C06F000000.json");
const TCB_V5: &[u8] = include_bytes!("../../vectors/tdx/collateral/tcb-90C06F000000.json");
const QE: &[u8] = include_bytes!("../../vectors/tdx/collateral/qe-identity.json");
const CHAIN: &[u8] = include_bytes!("../../vectors/tdx/collateral/tcb-chain.pem");
const ROOT_CRL: &[u8] = include_bytes!("../../vectors/tdx/crl/root.crl");
/// 2026-12-11 00:00 UTC, inside the window of every recorded file and list
/// (`TDX_NOW` of the proofs).
const NOW: u64 = 1_796_947_200;

/// The exact bytes of the `member` value of `doc`.
fn body<'a>(doc: &'a [u8], member: &[u8]) -> Option<&'a [u8]> {
    parse(doc)?.get(member).map(|n| n.raw)
}

fuzz_target!(|data: &[u8]| {
    if let Some(top) = parse(data) {
        assert!(data.len() <= MAX_DOC);
        if let Some(id) = top.get(b"enclaveIdentity").and_then(read_qe_identity) {
            assert!(id.levels.len() <= data.len());
        }
        if let Some(info) = top.get(b"tcbInfo").and_then(read_tcb_info) {
            assert!(info.levels.len() + info.identities.len() <= data.len());
        }
    }
    for c in pem::certificates(data).unwrap_or_default() {
        assert!(!c.is_empty() && c.len() <= data.len());
    }
    let crls: [&[u8]; 1] = [ROOT_CRL];
    if open(data, CHAIN, &crls, NOW, 0).is_some() {
        let b = body(data, b"tcbInfo");
        assert!(b.is_some() && (b == body(TCB_V4, b"tcbInfo") || b == body(TCB_V5, b"tcbInfo")));
    }
    if open_qe(data, CHAIN, &crls, NOW, 0).is_some() {
        let b = body(data, b"enclaveIdentity");
        assert!(b.is_some() && b == body(QE, b"enclaveIdentity"));
    }
});
