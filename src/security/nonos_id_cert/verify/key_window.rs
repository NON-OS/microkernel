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

//! Whether a trust-anchor key may verify at `now`. Pure, so kernel_proofs
//! checks it by path.
//!
//! The policy format gives valid_until_ms 0 the meaning "no expiry": the
//! decoder admits it (nonos_trust_anchor/decode/keys.rs) and nonos-sign
//! honours it (nonos-sign/src/verify/cert.rs key_in_window). The verifier
//! skipped such a key whenever the clock was plausible, so a policy the
//! tool verified was refused at spawn (NKA-2026-158). Same rule, here.

/// With no clock the window is not applied.
pub(crate) const fn key_in_window(
    valid_from_ms: u64,
    valid_until_ms: u64,
    now_ms: Option<u64>,
) -> bool {
    match now_ms {
        Some(ts) => ts >= valid_from_ms && (valid_until_ms == 0 || ts < valid_until_ms),
        None => true,
    }
}
