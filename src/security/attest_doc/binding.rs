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

//! Quote binding: `DmaPosture` (IOMMU vendor, enforcement, unconfined
//! grants, identity devices) and `qualifying_data`, which folds challenge,
//! registry root, release set and posture into the TPM qualifying data.

/// Domain separator. Without one, a digest computed here could be replayed as
/// a digest computed for some other purpose over the same bytes.
const BIND_CONTEXT: &[u8] = b"nonos.attest.bind.v4";

/// What the machine says about device DMA, bound into the quote beside the
/// registry root: which IOMMU, whether it enforces, how many mappings go
/// around it, and how many devices it still lets reach all of memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DmaPosture {
    pub vendor: u8,
    pub enforcing: bool,
    pub unconfined_grants: u32,
    pub identity_devices: u32,
}

/// Fold the challenge, the registry root, the release set and the DMA posture
/// into the value handed to the TPM as `qualifyingData`.
///
/// This is the load-bearing step of the whole design. A TPM quote signs two
/// things: the PCR values, and whatever the caller passed as qualifying data.
/// It knows nothing about capsules. If the registry root travelled beside the
/// quote instead of inside it, the root would be unsigned, and anyone could
/// attach an honest quote to a fabricated list of what is running, which is
/// precisely the claim the document exists to make.
///
/// Binding it here means the signature of the TPM covers the root transitively: a
/// verifier recomputes this digest from the challenge it issued and the root
/// it was shown, and any substitution of either produces a different value
/// than the one the TPM signed.
///
/// The release set (attest_registry release_set.rs) is bound beside the root:
/// the root names this machine running set, pids and caps included; the
/// release set is the same on every machine running the same release
/// capsules, so a verifier can hold a quote to a release.
///
/// The DMA posture is bound for the same reason. A document saying no mapping
/// goes around the IOMMU is worth nothing if that number could be edited after
/// the quote, so an attested boot with unconfined grants and one without are
/// different signed statements.
pub fn qualifying_data(
    challenge: &[u8; 32],
    registry_root: &[u8; 32],
    release_set: &[u8; 32],
    dma: &DmaPosture,
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(BIND_CONTEXT);
    hasher.update(challenge);
    hasher.update(registry_root);
    hasher.update(release_set);
    hasher.update(&[dma.vendor, u8::from(dma.enforcing)]);
    hasher.update(&dma.unconfined_grants.to_be_bytes());
    hasher.update(&dma.identity_devices.to_be_bytes());
    *hasher.finalize().as_bytes()
}
