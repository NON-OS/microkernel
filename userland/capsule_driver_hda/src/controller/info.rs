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

//! What the controller says about itself: GCAP, its version and its
//! stream counts, read from the global registers.

use crate::constants::{GCAP, GCTL, GSTS, INPAY, INTCTL, INTSTS, OUTPAY, STATESTS, VMAJ, VMIN};
use crate::controller::streams;
use crate::regs::Regs;

#[derive(Clone, Copy)]
pub struct ControllerInfo {
    pub gcap: u16,
    pub vmin: u8,
    pub vmaj: u8,
    pub outpay: u16,
    pub inpay: u16,
    pub gctl: u32,
    pub statests: u16,
    pub gsts: u16,
    pub intctl: u32,
    pub intsts: u32,
    pub input_streams: u8,
    pub output_streams: u8,
    pub bidi_streams: u8,
    pub addr64: u8,
}

impl ControllerInfo {
    pub fn read(regs: Regs) -> Self {
        // SAFETY: GCAP is a global register, inside the window (`crate::regs`).
        let gcap = unsafe { regs.r16(GCAP) };
        // SAFETY: as GCAP, each register read here.
        unsafe {
            Self {
                gcap,
                vmin: regs.r8(VMIN),
                vmaj: regs.r8(VMAJ),
                outpay: regs.r16(OUTPAY),
                inpay: regs.r16(INPAY),
                gctl: regs.r32(GCTL),
                statests: regs.r16(STATESTS),
                gsts: regs.r16(GSTS),
                intctl: regs.r32(INTCTL),
                intsts: regs.r32(INTSTS),
                input_streams: streams::input_streams(gcap),
                output_streams: streams::output_streams(gcap),
                bidi_streams: streams::bidi_streams(gcap),
                addr64: streams::addr64(gcap),
            }
        }
    }
}
