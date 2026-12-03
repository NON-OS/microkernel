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

//! The rule the image ceiling's staging applies, pure, so baked_trust_proofs
//! mounts it alone.

/// Why a build may not go on with the ceiling file it found, or `None`.
///
/// `strict` is a build that sets nonos-production or nonos-release. There the
/// ceiling is the one bound no capsule's own proof can raise, so the file must
/// be present, eight bytes, and not zero: each of those used to read back as
/// every capability (src/security/image_ceiling/value.rs). Any other build
/// keeps the unrestricted default for an absent file.
pub(super) fn ceiling_refusal(strict: bool, file: Option<&[u8]>) -> Option<String> {
    if !strict {
        return None;
    }
    match file {
        None => Some("a production or release kernel needs policy/image_capability_ceiling.bin".into()),
        Some(b) if b.len() != 8 => Some(format!(
            "policy/image_capability_ceiling.bin is {} bytes, not 8; a production or release kernel will not read it as unrestricted",
            b.len()
        )),
        Some(b) if b.iter().all(|&x| x == 0) => Some(
            "policy/image_capability_ceiling.bin is zero; a production or release kernel will not read it as unrestricted".into(),
        ),
        Some(_) => None,
    }
}
