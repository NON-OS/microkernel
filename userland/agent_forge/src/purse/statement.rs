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
//! The Statement of a bonded machine (abi/NOX_WORK_V1.md section 4), EIP-712
//! typed data in the "NONOS Bond" domain, as keyring op 30 signs it. A
//! shipped run is asserted as kind 2, RECEIPT: its subject is the job, the
//! run graph hash, and its body the package hash, the BLAKE3 of what it
//! delivered. A Statement that does not reproduce costs the machine its bond.

use nonos_nox_config::{domain_words_at, BOND};
use sha3::{Digest, Keccak256};

pub const STATEMENT_TYPE: &str = "Statement(bytes32 machineId,uint8 kind,bytes32 subject,\
uint64 seq,bytes32 body,bytes32 release,uint32 attestation)";
pub const RECEIPT: u8 = 2;
pub const SCORE: u8 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub machine: [u8; 32],
    pub kind: u8,
    pub subject: [u8; 32],
    pub seq: u64,
    pub body: [u8; 32],
    /// The imageId the machine says it ran, and the attestation it ran under.
    pub release: [u8; 32],
    pub attestation: u32,
}

/// The machine the receipts of a run are asserted by, and where they are judged:
/// the chain and, when the config holds none for it, the bond contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    pub id: [u8; 32],
    pub release: [u8; 32],
    pub attestation: u32,
    pub chain_id: u64,
    pub contract: Option<[u8; 20]>,
}

/// What the keyring gives back, as op 30 does: the signer and every hash
/// the signature is over, and `r || s || v` with `v` biased by 27.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    pub signer: [u8; 20],
    pub domain_separator: [u8; 32],
    pub struct_hash: [u8; 32],
    pub digest: [u8; 32],
    pub signature: [u8; 65],
}

pub fn keccak(b: &[u8]) -> [u8; 32] {
    Keccak256::digest(b).into()
}

fn word(v: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&v.to_be_bytes());
    w
}

impl Statement {
    pub fn struct_hash(&self) -> [u8; 32] {
        let fields = [
            keccak(STATEMENT_TYPE.as_bytes()),
            self.machine,
            word(u64::from(self.kind)),
            self.subject,
            word(self.seq),
            self.body,
            self.release,
            word(u64::from(self.attestation)),
        ];
        keccak(&fields.concat())
    }
}

impl Machine {
    /// The bond contract Statements are verified by on this chain.
    pub fn bond(&self) -> Result<[u8; 20], String> {
        match self.contract {
            Some(c) => Ok(c),
            None => nonos_nox_config::address(self.chain_id, BOND.contract)
                .map_err(|e| format!("{e:?}")),
        }
    }

    /// The domain separator, or why there is none for this chain.
    pub fn separator(&self) -> Result<[u8; 32], String> {
        Ok(keccak(&domain_words_at(&BOND, self.chain_id, self.bond()?)))
    }
}

/// The digest signed: `keccak(0x19 0x01 | domain separator | struct hash)`.
pub fn digest(separator: &[u8; 32], struct_hash: &[u8; 32]) -> [u8; 32] {
    keccak(&[&[0x19, 0x01][..], separator, struct_hash].concat())
}

/// The address of an uncompressed public key.
pub fn address(public: &[u8; 65]) -> [u8; 20] {
    let mut a = [0u8; 20];
    a.copy_from_slice(&keccak(&public[1..])[12..]);
    a
}

/// The public key a signature `r || s || v` over `digest` recovers to.
pub fn recover(digest: &[u8; 32], sig: &[u8; 65]) -> Option<[u8; 65]> {
    let (mut r, mut s) = ([0u8; 32], [0u8; 32]);
    r.copy_from_slice(&sig[..32]);
    s.copy_from_slice(&sig[32..64]);
    let rec = nonos_secp256k1::RecoverableSignature { r, s, recovery_id: sig[64].checked_sub(27)? };
    nonos_secp256k1::recover_public_key(digest, &rec)
}
