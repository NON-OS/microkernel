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

//! Capabilities: the bits a process holds, the token that carries them, the
//! core of the object model (`core`), the calls on held capabilities, and
//! what a receive could not hand out (`undelivered`).

extern crate alloc;

mod bits;
pub mod calls;
pub mod core;
pub mod held;
mod serial_debug;
mod types;
pub mod undelivered;
pub mod watch;

pub mod token;

pub use bits::{
    add_capability, bits_to_caps, capability_count, caps_to_bits, has_capability, remove_capability,
};
pub(crate) use serial_debug::serial_debug_cap;
pub use token::{
    clear_revocations, create_token, create_token_with_nonce, current_nonce_counter, default_nonce,
    from_bytes, is_revoked, is_token_not_revoked, is_token_signature_valid, mac64,
    revoke_all_for_owner, revoke_token, revoked_count, set_signing_key, sign_token, signing_key,
    to_bytes, token_material, verify_token, CapabilityToken, TOKEN_BINARY_SIZE, TOKEN_VERSION,
};
pub use types::Capability;
