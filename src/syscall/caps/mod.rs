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

//! Syscall capability helpers: re-exports token creation, signing,
//! verification and revocation, and the per-process token calls.

mod checks;
mod tokens;

pub use crate::capabilities::{
    create_token, revoke_token, sign_token, verify_token, Capability, CapabilityToken,
};

pub use tokens::{current_caps, current_caps_or_default, mint_process_token, revoke_process_token};
