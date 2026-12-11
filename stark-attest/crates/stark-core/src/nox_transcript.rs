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

//! The NOX proof profile Fiat-Shamir transcript: one chain over keccak256
//! from the profile label and id through the context, the trace and
//! composition roots, the OOD frame, the FRI roots, betas, final layer and
//! proof-of-work, to the query positions the DEEP checks and FRI share
//! (docs/security/stark-transcripts.md). It mirrors `transcript::Transcript`
//! in construction and is kept apart from it, so the kernel profile
//! challenges cannot change; the label and the profile id it absorbs first
//! separate every NOX challenge from every kernel one.

use crate::field::{Fp, Fp2, Fp4};
use crate::hash::keccak256;
use crate::nox_params::{CHALLENGE_FIELD_BITS, GRIND_BITS, LOG_BLOWUP, MAX_LOG_DOMAIN, N_QUERIES};
use alloc::vec::Vec;

/// The label of the transcript; never shared with another profile.
pub const LABEL: &[u8] = b"NONOS-NOX-STARK-V1";

/// The profile id: keccak256 of the parameters of the profile, so a proof made
/// under other values draws other challenges and fails.
pub fn profile_id() -> [u8; 32] {
    id_of([
        N_QUERIES as u64,
        LOG_BLOWUP as u64,
        GRIND_BITS as u64,
        CHALLENGE_FIELD_BITS as u64,
        MAX_LOG_DOMAIN as u64,
    ])
}

fn id_of(values: [u64; 5]) -> [u8; 32] {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(b"NONOS-NOX-PROFILE-V1");
    for v in values {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    keccak256(&buf)
}

pub struct NoxTranscript {
    state: [u8; 32],
    log_domain: u32,
}

impl NoxTranscript {
    /// A fresh transcript over an evaluation domain of `2^log_domain`
    /// points: the label, then the profile id, the domain size and the
    /// context keccak256, before anything the prover commits. Positions are
    /// drawn by mask, unbiased only on a power-of-two domain, so the domain
    /// is given as its log and refused outside `1..=MAX_LOG_DOMAIN`.
    pub fn new(context: &[u8], log_domain: u32) -> Option<NoxTranscript> {
        if log_domain == 0 || log_domain > MAX_LOG_DOMAIN {
            return None;
        }
        let mut t = NoxTranscript { state: keccak256(LABEL), log_domain };
        t.mix(0x00, &profile_id());
        t.mix(0x08, &(log_domain as u64).to_le_bytes());
        t.mix(0x09, &keccak256(context));
        Some(t)
    }

    /// The size of the evaluation domain, `2^log_domain`.
    pub fn domain(&self) -> usize {
        1usize << self.log_domain
    }

    fn mix(&mut self, tag: u8, data: &[u8]) {
        let mut buf = Vec::with_capacity(1 + 32 + data.len());
        buf.push(tag);
        buf.extend_from_slice(&self.state);
        buf.extend_from_slice(data);
        self.state = keccak256(&buf);
    }

    fn squeeze_u64(&mut self, tag: u8) -> u64 {
        self.mix(tag, &[]);
        let s = &self.state;
        u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]])
    }

    /// Absorb a commitment root.
    pub fn absorb_digest(&mut self, digest: &[u8; 32]) {
        self.mix(0x01, digest);
    }

    /// Absorb a base-field element.
    pub fn absorb_fp(&mut self, value: Fp) {
        self.mix(0x02, &value.value().to_le_bytes());
    }

    /// Absorb an `Fp4` element, its four coordinates in order.
    pub fn absorb_fp4(&mut self, value: Fp4) {
        for c in value.coords() {
            self.absorb_fp(c);
        }
    }

    /// Draw a query position in `[0, 2^log_domain)`, unbiased by the mask.
    pub fn challenge_index(&mut self) -> usize {
        (self.squeeze_u64(0x04) as usize) & (self.domain() - 1)
    }

    /// Draw a challenge from `Fp4`, each coordinate under its own tag.
    pub fn challenge_fp4(&mut self) -> Fp4 {
        let c = [0x06u8, 0x07, 0x0a, 0x0b].map(|t| Fp::from_u64(self.squeeze_u64(t)));
        Fp4::new(Fp2::new(c[0], c[1]), Fp2::new(c[2], c[3]))
    }

    fn pow_word(&self, nonce: u64) -> u64 {
        let mut buf = Vec::with_capacity(1 + 32 + 8);
        buf.push(0x05);
        buf.extend_from_slice(&self.state);
        buf.extend_from_slice(&nonce.to_le_bytes());
        let h = keccak256(&buf);
        u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
    }

    /// Prover: find the smallest nonce whose grinding word has `GRIND_BITS`
    /// leading zero bits, and bind it.
    pub fn grind(&mut self) -> u64 {
        let mut nonce = 0u64;
        while self.pow_word(nonce).leading_zeros() < GRIND_BITS {
            nonce = nonce.wrapping_add(1);
        }
        self.mix(0x05, &nonce.to_le_bytes());
        nonce
    }

    /// Verifier: accept the nonce only if it meets the work, binding it as the
    /// prover did.
    pub fn verify_pow(&mut self, nonce: u64) -> bool {
        if self.pow_word(nonce).leading_zeros() < GRIND_BITS {
            return false;
        }
        self.mix(0x05, &nonce.to_le_bytes());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::Transcript;

    #[test]
    fn same_inputs_same_challenges() {
        let (mut a, mut b) =
            (NoxTranscript::new(b"ctx", 20).unwrap(), NoxTranscript::new(b"ctx", 20).unwrap());
        for t in [&mut a, &mut b] {
            t.absorb_digest(&[7u8; 32]);
        }
        assert_eq!(a.challenge_fp4(), b.challenge_fp4());
        assert_eq!(a.challenge_index(), b.challenge_index());
    }

    #[test]
    fn context_changes_every_challenge() {
        let (mut a, mut b) = (
            NoxTranscript::new(b"bounty 1", 20).unwrap(),
            NoxTranscript::new(b"bounty 2", 20).unwrap(),
        );
        assert_ne!(a.challenge_fp4(), b.challenge_fp4());
    }

    #[test]
    fn separate_from_the_kernel_transcript() {
        let mut nox = NoxTranscript::new(b"", 24).unwrap();
        let mut kernel = Transcript::new(LABEL);
        nox.absorb_digest(&[1u8; 32]);
        kernel.absorb_digest(&[1u8; 32]);
        assert_ne!(nox.challenge_index(), kernel.challenge_index(1 << 24));
    }

    #[test]
    fn domain_outside_the_profile_is_refused() {
        assert!(NoxTranscript::new(b"", 0).is_none());
        assert!(NoxTranscript::new(b"", MAX_LOG_DOMAIN + 1).is_none());
        let mut t = NoxTranscript::new(b"", 5).unwrap();
        assert_eq!(t.domain(), 32);
        for _ in 0..256 {
            assert!(t.challenge_index() < 32);
        }
    }

    #[test]
    fn the_domain_size_changes_every_challenge() {
        let mut a = NoxTranscript::new(b"ctx", 16).unwrap();
        let mut b = NoxTranscript::new(b"ctx", 17).unwrap();
        assert_ne!(a.challenge_fp4(), b.challenge_fp4());
    }

    #[test]
    fn every_parameter_changes_the_profile_id() {
        let base = [
            N_QUERIES as u64,
            LOG_BLOWUP as u64,
            GRIND_BITS as u64,
            CHALLENGE_FIELD_BITS as u64,
            MAX_LOG_DOMAIN as u64,
        ];
        assert_eq!(id_of(base), profile_id());
        for i in 0..5 {
            let mut v = base;
            v[i] += 1;
            assert_ne!(id_of(v), profile_id());
        }
    }

    #[test]
    fn grinding_round_trips_and_binds() {
        let mut p = NoxTranscript::new(b"pow", 24).unwrap();
        let mut v = NoxTranscript::new(b"pow", 24).unwrap();
        let nonce = p.grind();
        assert!(v.verify_pow(nonce));
        assert_eq!(p.challenge_index(), v.challenge_index());
        let mut w = NoxTranscript::new(b"pow", 24).unwrap();
        assert!(!w.verify_pow(nonce.wrapping_add(1)) || nonce == u64::MAX);
    }
}
