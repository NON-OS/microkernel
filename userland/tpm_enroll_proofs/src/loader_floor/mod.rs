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

//! The rollback counter of the loader, its own files: the commands, the read
//! mapping and the read and raise sequences, here run against swtpm (REVIEW
//! R20). boot_proofs drives the same files against a scripted TPM.

#[path = "../../../../nonos-bootloader/src/security/tpm_nv/approvals.rs"]
pub mod approvals;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/authorize.rs"]
pub mod authorize;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/consts.rs"]
pub mod consts;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/floor_cmd.rs"]
pub mod floor_cmd;
#[path = "../../../../nonos-bootloader/src/security/anti_rollback/floor_rule.rs"]
pub mod floor_rule;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/floor_seq.rs"]
pub mod floor_seq;
#[path = "../../../../nonos-bootloader/src/loader/file/floor_shadow.rs"]
pub mod floor_shadow;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/name_check.rs"]
pub mod name_check;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/old_pair.rs"]
pub mod old_pair;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/pair.rs"]
pub mod pair;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/pair_cmd.rs"]
pub mod pair_cmd;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/pair_read.rs"]
pub mod pair_read;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/pair_state.rs"]
pub mod pair_state;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/pcr4.rs"]
pub mod pcr4;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/policy_cmd.rs"]
pub mod policy_cmd;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/policy_digest.rs"]
pub mod policy_digest;
#[path = "../../../../nonos-bootloader/src/security/anti_rollback/raise_rule.rs"]
pub mod raise_rule;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/settings_lock.rs"]
pub mod settings_lock;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/settings_mac.rs"]
pub mod settings_mac;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/settings_mark.rs"]
pub mod settings_mark;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/start.rs"]
pub mod start;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/submit.rs"]
pub mod submit;
#[path = "../../../../nonos-bootloader/src/security/tpm_nv/wire.rs"]
pub mod wire;
