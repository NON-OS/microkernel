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

//! The runtime gate, as a comparison: whether what the chain answered for a
//! configured contract is the code its pin names. The reads themselves are
//! nonos_eth_rpc request_storage and request_code, at `Pin::slot` and
//! `Pin::code_at`.

use crate::deploy::{Pin, PinnedCode};
use crate::final_token::final_code_matches;

/// Whether `code`, what eth_getCode answered at `pin.code_at()`, and `slot`,
/// what eth_getStorageAt answered at `pin.address` for `pin.slot()` (None
/// when the pin names no slot or the answer had none), are the pinned code.
/// A proxy must name exactly the pinned implementation, and empty code is
/// never a match. `code` may be left with words zeroed. The hash is
/// `keccak`: this crate holds none.
pub fn pin_matches(
    pin: &Pin,
    slot: Option<&[u8]>,
    code: &mut [u8],
    keccak: impl FnOnce(&[u8]) -> [u8; 32],
) -> bool {
    match pin.code {
        PinnedCode::Runtime(hash) => !code.is_empty() && keccak(code) == hash,
        PinnedCode::NoxFinal { implementation, hash } => {
            let mut want = [0u8; 32];
            want[12..].copy_from_slice(&implementation);
            slot == Some(&want[..]) && final_code_matches(code, &implementation, &hash, keccak)
        }
        PinnedCode::Unread => false,
    }
}
