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

//! The enrollment commands against a real TPM 2.0 implementation, with
//! tpm2-tools as the reference of the registrar.

mod activate_tests;
mod cert_ecc_tests;
mod cert_setup;
mod cert_tests;
mod da_lockout_tests;
mod device_secret_tests;
mod dir;
mod ek_tests;
mod floor_apart_tests;
mod floor_authorisation_tests;
mod floor_base_deleted_tests;
pub(crate) mod floor_release;
mod floor_shadow_tests;
mod floor_start_release;
mod floor_start_tests;
mod floor_tests;
mod hardened_raise_tests;
/// The kernel half of the floor shadow, for floor_shadow_tests.
#[path = "../../../../../../src/fs/blockfs_volume/shadow_field.rs"]
mod kernel_shadow;
mod nsh_ek_tests;
mod owner_state_tests;
mod pair_state_tests;
mod pcr_extend_tests;
mod pcrs_quote_tests;
mod pcrs_tests;
mod quote_tests;
mod raw_access_tests;
mod release;
mod resend_tests;
mod seal_tests;
mod settings_seal_tests;
mod sign_tests;
pub(crate) mod steps;
pub(crate) mod swtpm;
mod swtpm_io;
pub(crate) mod tools;
pub(crate) mod verify;
