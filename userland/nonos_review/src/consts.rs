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

//! The fixed numbers of NRV1 (abi/review.md).

pub const MAGIC: [u8; 4] = *b"NRV1";
pub const VERSION: u8 = 1;
/// magic, version, stars, reserved, release, receipt, written at, key, two lengths.
pub const HEAD_LEN: usize = 116;
pub const LISTING_MAX: usize = 128;
pub const TEXT_MAX: usize = 1024;
pub const SIG_LEN: usize = 64;
/// The first second of the year 2100: a review claiming a later time is
/// refused, so the time stays a date a clock can read. A key replaces its
/// own review only with one claiming a later time.
pub const WRITTEN_BEFORE: u64 = 4_102_444_800;
pub const MAX_LEN: usize = HEAD_LEN + LISTING_MAX + TEXT_MAX + SIG_LEN;
/// What the signature covers before the record: no other record signs these bytes.
pub const SIGN_DOMAIN: &[u8; 16] = b"NONOS.review.v1\0";
pub const TAG_CONTEXT: &str = "NONOS review tag v1";
