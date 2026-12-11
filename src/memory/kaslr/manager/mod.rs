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

//! The KASLR manager: entropy, slide choice, init, the boot nonce, hardware
//! RNG detection, subkey derivation, validation and slide integrity checks.

mod derive;
mod entropy;
mod hwrng;
mod init;
mod integrity;
mod nonce;
mod slide;
mod state;
mod validate;

pub use derive::derive_subkey;
pub use hwrng::has_hardware_rng;
pub use init::{boot_nonce, get_slide, init, is_initialized};
pub use integrity::verify_slide_integrity;
pub use nonce::seed_boot_nonce;
pub use validate::validate;
