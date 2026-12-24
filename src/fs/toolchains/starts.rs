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

//! The start table the build checked and baked (adr/0024, the table page):
//! a row for each program a toolchain start may name, empty while no
//! toolchain ships. The route reads its rows; nothing else does.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{parse_starts, StartRow};
use spin::Once;

/*
 * A static, read through black_box, so the table stays one contiguous run
 * in .rodata where a verifier of the image finds it, as the records do
 * (records.rs). The build copied the bytes it checked to OUT_DIR, the table
 * of no row when the trust set holds none (build_toolchain_starts.rs).
 */
static STARTS: [u8; include_bytes!(env!("NONOS_TOOLCHAIN_STARTS_FILE")).len()] =
    *include_bytes!(env!("NONOS_TOOLCHAIN_STARTS_FILE"));

static PARSED: Once<Vec<StartRow>> = Once::new();

/// The baked rows. The build refused a table the parser refuses, so the
/// empty answer of a refusal here starts nothing rather than a wrong row.
pub fn starts() -> &'static [StartRow] {
    PARSED.call_once(|| parse_starts(core::hint::black_box(&STARTS)).unwrap_or_default())
}
