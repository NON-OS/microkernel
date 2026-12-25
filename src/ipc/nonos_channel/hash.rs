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

//! The IPC message checksum: a keyed BLAKE3 over both names, the timestamp
//! and the payload, under a key derived at boot from the random source.

use spin::Once;

const DS_IPC_SECRET: &str = "NONOS:IPC:SECRET:v1";
const DS_MSG_MAC: &str = "NONOS:IPC:MAC:v1";

static IPC_SECRET: Once<[u8; 32]> = Once::new();

pub fn init_ipc_secret() -> Result<(), &'static str> {
    let (mut drawn, mut key) = ([0u8; 32], [0u8; 32]);
    init_from(&mut drawn, &mut key)
}

/// The MAC key derived from random bytes drawn into `drawn`, through `key`,
/// and kept. Both are wiped whichever way it ends.
pub(crate) fn init_from(drawn: &mut [u8; 32], key: &mut [u8; 32]) -> Result<(), &'static str> {
    let filled = crate::crypto::random_api::get_bytes_secure(drawn);
    if filled.is_ok() {
        *key = *blake3::Hasher::new_derive_key(DS_IPC_SECRET).update(drawn).finalize().as_bytes();
        IPC_SECRET.call_once(|| *key);
    }
    crate::crypto::secure_zero(drawn);
    crate::crypto::secure_zero(key);
    filled.map_err(|_| "rng failed to seed IPC MAC key")
}

#[inline]
fn get_ipc_secret() -> Result<&'static [u8; 32], &'static str> {
    IPC_SECRET.get().ok_or("IPC MAC key is not initialized")
}

#[inline]
pub fn compute_checksum(
    from: &str,
    to: &str,
    data: &[u8],
    ts_ms: u64,
) -> Result<u64, &'static str> {
    let secret = get_ipc_secret()?;
    let mac = blake3::Hasher::new_keyed(secret)
        .update(DS_MSG_MAC.as_bytes())
        .update(from.as_bytes())
        .update(&[0xF0])
        .update(to.as_bytes())
        .update(&ts_ms.to_le_bytes())
        .update(data)
        .finalize();
    let b = mac.as_bytes();
    Ok(u64::from_le_bytes([b[24], b[25], b[26], b[27], b[28], b[29], b[30], b[31]]))
}

#[inline]
pub(super) fn verify_checksum(
    from: &str,
    to: &str,
    data: &[u8],
    ts_ms: u64,
    expected: u64,
) -> bool {
    let Ok(computed) = compute_checksum(from, to, data, ts_ms) else { return false };
    let mut diff = 0u64;
    diff |= computed ^ expected;
    diff == 0
}
