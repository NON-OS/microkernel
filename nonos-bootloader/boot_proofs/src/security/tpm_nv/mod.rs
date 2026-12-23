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

// The rollback counter of the loader: its commands, the read mapping and the
// read and raise sequences, all transport-free (REVIEW R20). Only the TCG2
// wrapper, floor.rs, stays behind.
#[path = "../../../../src/security/tpm_nv/approvals.rs"]
pub mod approvals;
#[path = "../../../../src/security/tpm_nv/authorize.rs"]
pub mod authorize;
#[path = "../../../../src/security/tpm_nv/consts.rs"]
pub mod consts;
#[path = "../../../../src/security/tpm_nv/floor_cmd.rs"]
pub mod floor_cmd;
#[path = "../../../../src/security/tpm_nv/floor_seq.rs"]
pub mod floor_seq;
#[path = "../../../../src/security/tpm_nv/name_check.rs"]
pub mod name_check;
#[path = "../../../../src/security/tpm_nv/old_pair.rs"]
pub mod old_pair;
#[path = "../../../../src/security/tpm_nv/pair.rs"]
pub mod pair;
#[path = "../../../../src/security/tpm_nv/pair_cmd.rs"]
pub mod pair_cmd;
#[path = "../../../../src/security/tpm_nv/pair_read.rs"]
pub mod pair_read;
#[path = "../../../../src/security/tpm_nv/pair_state.rs"]
pub mod pair_state;
#[path = "../../../../src/security/tpm_nv/pcr4.rs"]
pub mod pcr4;
#[path = "../../../../src/security/tpm_nv/pcr4_note.rs"]
pub mod pcr4_note;
#[path = "../../../../src/security/tpm_nv/policy_cmd.rs"]
pub mod policy_cmd;
#[path = "../../../../src/security/tpm_nv/policy_digest.rs"]
pub mod policy_digest;
#[path = "../../../../src/security/tpm_nv/settings_lock.rs"]
pub mod settings_lock;
#[path = "../../../../src/security/tpm_nv/settings_mac.rs"]
pub mod settings_mac;
#[path = "../../../../src/security/tpm_nv/settings_mark.rs"]
pub mod settings_mark;
#[path = "../../../../src/security/tpm_nv/start.rs"]
pub mod start;
#[path = "../../../../src/security/tpm_nv/submit.rs"]
pub mod submit;
#[path = "../../../../src/security/tpm_nv/wire.rs"]
pub mod wire;
