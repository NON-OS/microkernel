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

//! The laptop's radio switch, as the firmware reports it beside the
//! wireless card: a Dell radio button device (DELRBTN, DELLABCE), whose
//! CRBT says what kind of control it is and GRBT its reading; or a
//! ThinkPad hotkey device (LEN0068, LEN0268, IBM0068), whose WLSW is the
//! switch's reading. The ids and methods are those Linux's drivers use
//! (drivers/platform/x86/dell/dell-rbtn.c; thinkpad_acpi.c, whose hotkey
//! ids are IBM0068, LEN0068 and LEN0268, the last its "HKEY_V2"). The first present device with one of these ids answers, and
//! its integers come back as the firmware gave them: what they mean is
//! decoded by whoever asks. Read only: nothing is written to firmware.

use crate::load::Aml;
use crate::namespace::{Id, Seg};
use crate::platform::{child, integer, DeviceInfo, Eval, PRESENT};
use alloc::vec::Vec;

pub const DELL_HIDS: [&[u8]; 2] = [b"DELRBTN", b"DELLABCE"];
pub const THINKPAD_HIDS: [&[u8]; 3] = [b"LEN0068", b"LEN0268", b"IBM0068"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Dell,
    ThinkPad,
}

impl Source {
    /// The kind byte the wire carries.
    pub const fn kind(self) -> u8 {
        match self {
            Source::Dell => 1,
            Source::ThinkPad => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// CRBT, then GRBT.
    Dell { kind: u64, state: u64 },
    /// WLSW.
    ThinkPad { switch: u64 },
}

/// The first present device that is one of the sources, by _HID or _CID.
pub fn radio_switch_device(devices: &[DeviceInfo]) -> Option<(Source, Id)> {
    devices.iter().filter(|d| d.sta & PRESENT != 0).find_map(|d| {
        let mut ids = d.hid.iter().chain(&d.cids).map(|h| h.bytes());
        let source = ids.find_map(|h| {
            if DELL_HIDS.contains(&h) {
                Some(Source::Dell)
            } else if THINKPAD_HIDS.contains(&h) {
                Some(Source::ThinkPad)
            } else {
                None
            }
        })?;
        Some((source, d.id))
    })
}

/// A method's integer: None when it is absent, faults, or answers with
/// anything but an integer.
fn int(aml: &mut Aml, eval: &mut Eval<'_>, dev: Id, seg: Seg) -> Option<u64> {
    child(aml, eval, dev, seg, Vec::new())?.ok().as_ref().and_then(integer)
}

/// The source's reading; None when a method it needs does not answer.
pub fn read(aml: &mut Aml, eval: &mut Eval<'_>, source: Source, dev: Id) -> Option<Reading> {
    match source {
        Source::Dell => {
            let kind = int(aml, eval, dev, *b"CRBT")?;
            let state = int(aml, eval, dev, *b"GRBT")?;
            Some(Reading::Dell { kind, state })
        }
        Source::ThinkPad => Some(Reading::ThinkPad { switch: int(aml, eval, dev, *b"WLSW")? }),
    }
}

impl Reading {
    /// The wire's body: the kind byte, seven zero bytes, then two
    /// little-endian u64s (Dell: CRBT, GRBT; ThinkPad: WLSW, 0).
    pub fn body(&self) -> [u8; 24] {
        let (kind, a, b) = match *self {
            Reading::Dell { kind, state } => (Source::Dell.kind(), kind, state),
            Reading::ThinkPad { switch } => (Source::ThinkPad.kind(), switch, 0),
        };
        let mut out = [0u8; 24];
        out[0] = kind;
        out[8..16].copy_from_slice(&a.to_le_bytes());
        out[16..24].copy_from_slice(&b.to_le_bytes());
        out
    }
}
