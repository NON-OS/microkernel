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

extern crate alloc;
use super::audit::QuantumAuditLog;
use super::pq_ops::{pq_decapsulate, pq_encapsulate, pq_sign, pq_verify};
use super::rng::QuantumRng;
use super::threat::KernelThreatAI;
use super::types::{QuantumAlgorithm, ThreatDetectionEngine};
use super::vault::QuantumKeyVault;
use alloc::{sync::Arc, vec::Vec};

pub struct QuantumSecurityEngine {
    pub vault: Arc<QuantumKeyVault>,
    pub rng: Arc<QuantumRng>,
    pub threat_ai: Arc<KernelThreatAI>,
    pub audit: Arc<QuantumAuditLog>,
}

impl QuantumSecurityEngine {
    pub fn new() -> Self {
        Self {
            vault: Arc::new(QuantumKeyVault::new()),
            rng: Arc::new(QuantumRng::new()),
            threat_ai: Arc::new(KernelThreatAI::new()),
            audit: Arc::new(QuantumAuditLog::new()),
        }
    }

    pub fn sign(
        &self,
        algo: QuantumAlgorithm,
        message: &[u8],
        sk: &[u8],
    ) -> Result<Vec<u8>, &'static str> {
        pq_sign(&algo, message, sk)
    }

    pub fn verify(
        &self,
        algo: QuantumAlgorithm,
        message: &[u8],
        sig: &[u8],
        pk: &[u8],
    ) -> Result<bool, &'static str> {
        pq_verify(&algo, message, sig, pk)
    }

    pub fn encapsulate(
        &self,
        algo: QuantumAlgorithm,
        pk: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>), &'static str> {
        pq_encapsulate(&algo, pk)
    }

    pub fn decapsulate(
        &self,
        algo: QuantumAlgorithm,
        ct: &[u8],
        sk: &[u8],
    ) -> Result<Vec<u8>, &'static str> {
        pq_decapsulate(&algo, ct, sk)
    }

    pub fn detect_threat(&self, input: &[u8]) -> Option<alloc::string::String> {
        let res = self.threat_ai.detect_threat(input);
        if let Some(ref threat) = res {
            self.audit.log_event("threat_detected", threat, None);
        }
        res
    }
}
