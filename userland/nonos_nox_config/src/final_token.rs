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

//! the final implementation of $NOX, NONOS_NOX_FINAL, as the code behind the
//! the ERC-1967 proxy of token identifies it. The same pin as
//! nox/vyper/tools/final_token_pin.json, which deploy_plan.py final_ok()
//! holds the token to.

use crate::deploy::PinnedCode;
use crate::hex::{hex20, hex32};

/// The implementation slot of ERC-1967, keccak-256("eip1967.proxy.implementation")
/// minus one.
pub const IMPLEMENTATION_SLOT: [u8; 32] =
    hex32("360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc");

/// What noxVersion() names the final implementation.
pub const NOX_FINAL_VERSION: &str = "NONOS_NOX_FINAL";

/// The runtime code of the final implementation, in bytes.
pub const NOX_FINAL_RUNTIME_LEN: usize = 14_389;

/// The byte offsets of the two 32-byte UUPSUpgradeable of the runtime.__self
/// words, each the address of the implementation, left-padded.
pub const NOX_FINAL_SELF_WORDS: [usize; 2] = [4_938, 5_102];

/// keccak-256 of the runtime with both __self words zeroed.
pub const NOX_FINAL_CODE_HASH: [u8; 32] =
    hex32("5e2d5b0ae360d0bc2744d315e59c5eadf5982835ed82a05d670f5e960c75d23f");

/// The NOX of the final implementation mainnet has run since block 26,574,147.
pub const NOX_FINAL_IMPLEMENTATION: [u8; 20] = hex20("961df76e76c4455fb7580a5e0330f03e4c07d409");

/// The pin of NOX on mainnet and on the devnet fork: the proxy names
/// NOX_FINAL_IMPLEMENTATION, whose code hashes to NOX_FINAL_CODE_HASH.
pub const NOX_FINAL: PinnedCode =
    PinnedCode::NoxFinal { implementation: NOX_FINAL_IMPLEMENTATION, hash: NOX_FINAL_CODE_HASH };

/// Whether `ret`, the raw return of noxVersion(), is exactly
/// NOX_FINAL_VERSION as standard ABI: offset 32, the length, the bytes,
/// zero padding, and nothing after.
pub fn nox_version_matches(ret: &[u8]) -> bool {
    let text = NOX_FINAL_VERSION.as_bytes();
    let mut head = [0u8; 64];
    head[31] = 32;
    head[63] = text.len() as u8;
    let padded = text.len().div_ceil(32) * 32;
    let Some((h, rest)) = ret.split_at_checked(64) else { return false };
    let Some((t, pad)) = rest.split_at_checked(text.len()) else { return false };
    h == head && t == text && pad.len() == padded - text.len() && pad.iter().all(|b| *b == 0)
}

/// Whether `code`, read at `implementation`, is the final implementation
/// runtime: its length, both __self words equal to `implementation`, and,
/// with both zeroed, its keccak-256 the pinned one. `code` is left with the
/// words it held at those offsets zeroed. The hash is `keccak`: this crate
/// holds none.
pub fn nox_final_code_matches(
    code: &mut [u8],
    implementation: &[u8; 20],
    keccak: impl FnOnce(&[u8]) -> [u8; 32],
) -> bool {
    final_code_matches(code, implementation, &NOX_FINAL_CODE_HASH, keccak)
}

/// nox_final_code_matches against `hash`, the one a pin carries.
pub(crate) fn final_code_matches(
    code: &mut [u8],
    implementation: &[u8; 20],
    hash: &[u8; 32],
    keccak: impl FnOnce(&[u8]) -> [u8; 32],
) -> bool {
    if code.len() != NOX_FINAL_RUNTIME_LEN {
        return false;
    }
    let mut own = [0u8; 32];
    own[12..].copy_from_slice(implementation);
    for at in NOX_FINAL_SELF_WORDS {
        let Some(word) = code.get_mut(at..at + 32) else { return false };
        if *word != own {
            return false;
        }
        word.fill(0);
    }
    keccak(code) == *hash
}
