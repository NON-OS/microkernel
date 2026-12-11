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

//! The release set, pure: the measurements of what is running, without
//! pids, caps, authority or timing, so every machine running the same
//! the capsules of the release reaches the same digest. The registry root says what
//! this machine runs; this says which release it runs. Tested in
//! userland/kernel_proofs/src/attest_release_set.rs.

/// Domain separator: a release-set digest is never another blake3 value.
pub const RELEASE_DOMAIN: &[u8] = b"nonos.attest.release-set.v1";

/// BLAKE3 over the domain, the count of distinct measurements, then each
/// once, in byte order. `measurements` is sorted in place.
pub(crate) fn release_set(measurements: &mut [[u8; 32]]) -> [u8; 32] {
    measurements.sort_unstable();
    let mut distinct: u32 = 0;
    let mut i = 0;
    while i < measurements.len() {
        if i == 0 || measurements[i] != measurements[i - 1] {
            distinct += 1;
        }
        i += 1;
    }
    let mut hasher = blake3::Hasher::new();
    hasher.update(RELEASE_DOMAIN);
    hasher.update(&distinct.to_be_bytes());
    let mut j = 0;
    while j < measurements.len() {
        if j == 0 || measurements[j] != measurements[j - 1] {
            hasher.update(&measurements[j]);
        }
        j += 1;
    }
    *hasher.finalize().as_bytes()
}
