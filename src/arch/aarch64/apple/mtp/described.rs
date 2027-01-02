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

//! MTP as the device tree of the boot describes it (`arch::fdt::find::mtp`),
//! kept from boot for the driver to bring up. Set once; a second call
//! changes nothing.

// Pre-MMU safe: no atomic swap while the boot CPU runs untranslated.
use crate::arch::aarch64::boot_cell::BootOnce as Once;

use crate::arch::fdt::find::mtp::MtpInfo;
use crate::arch::fdt::find::mtp_left_out::LeftOut;
use crate::arch::fdt::find::mtp_part::Part;
use crate::arch::fdt::FdtError;

use super::super::mtp_state::Off;

static DESCRIBED: Once<Result<Option<MtpInfo>, FdtError>> = Once::new();
static RANGE: Once<(u64, u64)> = Once::new();
static SRAM: Once<(u64, u64)> = Once::new();
static REFUSED_AT: Once<Part> = Once::new();
static LEFT_OUT: Once<LeftOut> = Once::new();

/// `range` is the device addresses its DART is meant for, base and length.
pub fn describe(mtp: Result<Option<MtpInfo>, FdtError>, range: Option<(u64, u64)>) {
    if let Some(range) = range {
        RANGE.call_once(|| range);
    }
    DESCRIBED.call_once(|| mtp);
}

/// MTP, None for a tree without one, or why it was refused; None before
/// boot recorded either.
pub fn described() -> Option<&'static Result<Option<MtpInfo>, FdtError>> {
    DESCRIBED.get()
}

pub(super) fn range() -> Option<(u64, u64)> {
    RANGE.get().copied()
}

pub fn describe_sram(sram: Option<(u64, u64)>) {
    if let Some(sram) = sram {
        SRAM.call_once(|| sram);
    }
}

pub(super) fn sram() -> Option<(u64, u64)> {
    SRAM.get().copied()
}

pub fn describe_refused(at: Option<Part>) {
    if let Some(at) = at {
        REFUSED_AT.call_once(|| at);
    }
}

pub(super) fn refused_at() -> Option<Part> {
    REFUSED_AT.get().copied()
}

pub fn describe_left_out(why: Option<LeftOut>) {
    if let Some(why) = why {
        LEFT_OUT.call_once(|| why);
    }
}

/// Why the first stage left MTP out of the tree, on a machine that has one.
pub fn left_out() -> Option<Off> {
    LEFT_OUT.get().map(|why| match why {
        LeftOut::Unread => Off::Unread,
        LeftOut::NoDart => Off::NoDart,
    })
}
