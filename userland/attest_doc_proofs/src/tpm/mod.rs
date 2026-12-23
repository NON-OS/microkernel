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

//! A TPM the proofs hold: it signs a whole version 6 document over the
//! registry entries it is given, with a log that replays to its registers.
//! The parts are those nsh_attest_proofs builds its hosts from.

#[path = "../../../nsh_attest_proofs/src/build/ak.rs"]
mod ak;
#[path = "../../../nsh_attest_proofs/src/build/attest.rs"]
mod attest;
/// The encoder of the kernel, unchanged: every document a test checks is laid
/// out by it, so a form the kernel writes and the reader refuses fails here.
#[path = "../../../../src/security/attest_doc/document.rs"]
pub mod document;
#[path = "../../../nsh_attest_proofs/src/build/sig.rs"]
mod sig;
#[path = "../../../nsh_attest_proofs/src/build/tcg.rs"]
mod tcg;
#[path = "../../../nsh_attest_proofs/src/build/tcg_event.rs"]
mod tcg_event;
#[path = "../../../nsh_attest_proofs/src/build/tcg_log.rs"]
mod tcg_log;

use nonos_hash::sha256;
use nsh_attest::consts::QUOTED_PCRS_V4;
use nsh_attest::steps::binding::{qualifying_data, DmaPosture};
use nsh_attest::steps::{fold, set_of};

use document::AttestationDoc;

pub struct Machine {
    pub challenge: [u8; 32],
    pub entries: Vec<u8>,
    pub pcr8: [u8; 32],
    pub pcr9: [u8; 32],
    /// Vendor, enforcing, mappings around the unit, devices with full reach.
    pub dma: (u8, bool, u32, u32),
    /// The set the kernel had signed beside the list, when it is not the true one.
    pub set: Option<[u8; 32]>,
    /// Whether the firmware kept a log.
    pub log: bool,
    /// Changes the document after the TPM signed it.
    pub edit: fn(&mut AttestationDoc),
}

/// Bytes of one registry entry (src/security/attest_registry).
pub const ENTRY_LEN: usize = 45;

/// What register 9 holds for a kernel admitted under a root, worked out
/// apart from the code under test.
pub fn register_9(kernel: &[u8; 32], root: &[u8; 32]) -> [u8; 32] {
    let event = sha256(&sha256(&[&kernel[..], root].concat()));
    sha256(&[&[0; 32][..], &event].concat())
}

impl Machine {
    pub fn new(challenge: [u8; 32], entries: Vec<u8>, pcr9: [u8; 32]) -> Self {
        let (pcr8, dma) = ([8; 32], (1, true, 0, 0));
        Machine { challenge, entries, pcr8, pcr9, dma, set: None, log: true, edit: |_| {} }
    }

    /// The document this machine hands over.
    pub fn document(&self) -> Vec<u8> {
        let log = tcg_log::Log::standard();
        let value = |i: u8| match i {
            8 => self.pcr8,
            9 => self.pcr9,
            _ => log.pcrs[usize::from(i)],
        };
        let values: Vec<[u8; 32]> = QUOTED_PCRS_V4.iter().map(|&i| value(i)).collect();
        let root = fold(&self.entries);
        let set = self.set.unwrap_or_else(|| set_of(&self.entries));
        let (vendor, enforcing, unconfined_grants, identity_devices) = self.dma;
        let posture = DmaPosture { vendor, enforcing, unconfined_grants, identity_devices };
        let extra = qualifying_data(&self.challenge, &root, &set, &posture);
        let attest = attest::Quote::honest(&extra, &QUOTED_PCRS_V4, &values).bytes();
        let key = ak::Key::new(1);
        let (r, s) = key.sign(&sha256(&attest), 0);
        let mut doc = AttestationDoc {
            challenge: self.challenge,
            registry_root: root,
            release_set: set,
            capsule_count: (self.entries.len() / ENTRY_LEN) as u32,
            registry_complete: true,
            iommu_vendor: vendor,
            iommu_enforcing: enforcing,
            unconfined_grants,
            identity_devices,
            pcrs: core::array::from_fn(|i| values[i]),
            log: if self.log { log.bytes } else { Vec::new() },
            attest,
            signature: sig::tpmt(0x0018, 0x000B, &r, &s),
            ak_public: key.public(),
        };
        assert!(document::log_fits(&doc.log), "the kernel would refuse this log");
        (self.edit)(&mut doc);
        doc.encode()
    }
}
