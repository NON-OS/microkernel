// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

/// The raw Ed25519 half of the kernel key the repository publishes: the last 32
/// bytes, since the file may carry an envelope.
const PUBLISHED_ED25519: &str = "../nonos-data/trust/keys/kernel_signing_ed25519.pub";
const PUBLISHED_MLDSA65: &str = "../nonos-data/trust/keys/kernel_mldsa65.pub";

/// Whether the two kernel keys of this loader are the ones the repository
/// publishes for a release. `None` when it has no copy of them to compare with.
fn is_release_key(
    ed25519: &[u8; 32],
    mldsa65: &[u8; 1952],
    published: Option<(Vec<u8>, Vec<u8>)>,
) -> Option<bool> {
    let (ed, pq) = published?;
    if ed.len() < 32 || pq.len() < 1952 {
        return None;
    }
    Some(ed.ends_with(ed25519) && pq.ends_with(mldsa65))
}
