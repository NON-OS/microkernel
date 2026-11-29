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

//! The release policy key this loader was built to trust, staged by build.rs
//! from NONOS_DEVICE_POLICY_PUBKEY: the P-256 key the kernel's device secret
//! trusts too. All zero when the build had none; the floor is then off.

use super::approvals::Approvals;
use super::authorize::Policy;

const RELEASE_KEY: &[u8; 64] = include_bytes!(concat!(env!("OUT_DIR"), "/device_policy_p256.pub"));

/// The floor's policy under this loader's key and the release's `approvals`;
/// `None` when the build staged no key.
pub fn release_policy(approvals: Approvals) -> Option<Policy> {
    if RELEASE_KEY.iter().all(|&b| b == 0) {
        return None;
    }
    let mut key_x = [0u8; 32];
    let mut key_y = [0u8; 32];
    key_x.copy_from_slice(&RELEASE_KEY[..32]);
    key_y.copy_from_slice(&RELEASE_KEY[32..]);
    Some(Policy { key_x, key_y, approvals })
}
