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

//! The Apple boot object: the raw first stage with a release kernel
//! appended where the stage looks for it.

pub mod compose;
pub mod elf_symbol;
pub mod evidence;
pub mod exec_window;
pub mod public_key;
pub mod stage_measure;
pub mod window_fit;

// The stage reading of the carried kernel, its signatures and its
// admission, mounted as they are, with the image format of the loader, signed
// message and self-attestation check that the stage mounts in turn.
// kernel_check and admitted name them `crate::...`.
#[path = "../../../nonos-apple-stage1/src/admitted.rs"]
pub mod admitted;
#[path = "../../../nonos-apple-stage1/src/carry.rs"]
pub mod carry;
#[path = "../../../nonos-apple-stage1/src/carry_evidence.rs"]
pub mod carry_evidence;
#[allow(dead_code, unused_imports, clippy::op_ref)]
#[path = "../../../nonos-bootloader/src/image_format/mod.rs"]
pub mod image_format;
#[path = "../../../nonos-bootloader/src/kernel_verify/self_attest_check.rs"]
pub mod self_attest_check;
#[path = "../../../nonos-bootloader/src/kernel_verify/signature_message.rs"]
pub mod signature_message;
// Signed is sealed by a private field, as the stage wants it.
#[allow(clippy::manual_non_exhaustive)]
#[path = "../../../nonos-apple-stage1/src/kernel_check.rs"]
pub mod kernel_check;

// The reading and placing of the kernel by the stage, for window_fit.
#[path = "../../../nonos-bootloader/src/arch/aarch64/cpu/image_header.rs"]
pub mod image_header;
#[path = "../../../nonos-bootloader/src/loader/core/exec/image_rules.rs"]
pub mod image_rules;
#[path = "../../../nonos-apple-stage1/src/kernel_load.rs"]
pub mod kernel_load;
#[path = "../../../nonos-apple-stage1/src/kernel_load_elf.rs"]
pub mod kernel_load_elf;
#[path = "../../../nonos-apple-stage1/src/kernel_load_elf_fields.rs"]
pub mod kernel_load_elf_fields;
#[path = "../../../nonos-apple-stage1/src/kernel_load_place.rs"]
pub mod kernel_load_place;

pub use compose::{check, compose, Carried, Refusal, Trust};
pub use nonos_mldsa65::PUBLIC_LEN;
