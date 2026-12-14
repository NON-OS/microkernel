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

//! The frames of DEV_QUOTE (64) and DEV_QUOTED (65), ADR 0003, read by the
//! keyring: wire.rs has the table of every op.

use super::wire::{app_named, pid_and_rest, APP_MAX};

/// The longest receipt and trailer quoted: those the kernel takes.
pub const RECEIPT_MAX: usize = 65_536;
pub const TRAILER_MAX: usize = 4_096;

/// What a DEV_QUOTE asks: the app the key is derived for, the caps the
/// program requires, the receipt of its build and its trailer.
pub struct Quote<'a> {
    pub app: &'a [u8],
    pub caps: u64,
    pub receipt: &'a [u8],
    pub trailer: &'a [u8],
}

/// `n` length-prefixed bytes from the front of `b`, at most `max`.
fn take_sized(b: &[u8], max: usize) -> Option<(&[u8], &[u8])> {
    let (len, rest) = b.split_at_checked(4)?;
    let len = u32::from_le_bytes(len.try_into().ok()?) as usize;
    (len <= max).then_some(())?;
    rest.split_at_checked(len)
}

/// The pid and the quote of a DEV_QUOTE request, nothing past its fields.
pub fn parse_quote(payload: &[u8]) -> Option<(u32, Quote<'_>)> {
    let (pid, rest) = pid_and_rest(payload)?;
    let (app, rest) = take_sized(rest, APP_MAX).filter(|(a, _)| app_named(a))?;
    let (caps, rest) = rest.split_at_checked(8)?;
    let caps = u64::from_le_bytes(caps.try_into().ok()?);
    let (receipt, rest) = take_sized(rest, RECEIPT_MAX)?;
    let (trailer, rest) = take_sized(rest, TRAILER_MAX)?;
    rest.is_empty().then_some((pid, Quote { app, caps, receipt, trailer }))
}

/// The pid of a DEV_QUOTED request, which carries nothing else.
pub fn parse_quoted(payload: &[u8]) -> Option<u32> {
    let (pid, rest) = pid_and_rest(payload)?;
    rest.is_empty().then_some(pid)
}
