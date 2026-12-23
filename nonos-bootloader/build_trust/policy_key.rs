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

include!("p256_point.rs");

/// The P-256 policy key a loader is built with, from the bytes `read` of its
/// file: 64 bytes, x then y. A build with no release key carries zeros, which
/// the loader takes for no key; a `production` build is not made without one, and no
/// build with bytes that are no point of the curve (p256_point.rs).
fn device_policy_key(read: Option<Vec<u8>>, production: bool) -> Result<Vec<u8>, String> {
    let key = read.unwrap_or_else(|| vec![0u8; 64]);
    if key.len() != 64 {
        return Err(format!("the device policy key must be 64 bytes (x || y), got {}", key.len()));
    }
    if production && key.iter().all(|&b| b == 0) {
        return Err("a production bootloader requires the device policy key".into());
    }
    if key.iter().any(|&b| b != 0) && !on_p256(&key) {
        return Err("the device policy key is no point of the curve P-256".into());
    }
    Ok(key)
}
