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

//! The toolchain records the build checked and baked (adr/0024): one record
//! a bundle, sorted, empty while no bundle ships.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{parse_records, Record};
use spin::Once;

/*
 * A static, read through black_box, so the records stay one contiguous run
 * in .rodata where a verifier of the image finds them, as the policy root
 * does (security/capsule_attest/policy_root.rs).
 */
static RECORDS: [u8; include_bytes!(env!("NONOS_TOOLCHAIN_RECORDS_FILE")).len()] =
    *include_bytes!(env!("NONOS_TOOLCHAIN_RECORDS_FILE"));

static PARSED: Once<Vec<Record>> = Once::new();

/// The baked records. The build refused a file the parser refuses, so the
/// empty answer of a refusal here serves no bundle rather than a wrong one.
pub(super) fn records() -> &'static [Record] {
    PARSED.call_once(|| parse_records(core::hint::black_box(&RECORDS)).unwrap_or_default())
}
