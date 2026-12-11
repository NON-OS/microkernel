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

//! The ways `hwreport --send` ends without the receipt sent, each named.
//! None of them sent anything: a receipt leaves only through the carrier,
//! and the carrier only with the approval of the person.

use alloc::format;
use alloc::string::String;

use crate::pure::code;
use crate::pure::sent::words;

pub enum SendFailed {
    /// The kernel would not arm a code for the receipt.
    Ask(i64),
    /// No line was typed in time, or the input would not be read.
    NoCode(i64),
    Code(code::Refused),
    /// The code was not the one shown; the ask is closed.
    NotApproved(i64),
    /// nonos.prove.fetch did not answer the call.
    Call(i32),
    /// The carrier answered with a refusal (pure::sent).
    Carrier(i32),
    /// The carrier named the receipt by another digest.
    Digest,
    /// The carrier did not finish within the wait.
    Wait,
}

impl SendFailed {
    pub fn message(&self) -> String {
        match self {
            SendFailed::Ask(-16) => {
                "a wrong code was typed a moment ago; wait, then send again".into()
            }
            SendFailed::Ask(-13) => {
                "too many codes went unconfirmed since this machine started; restart it to send".into()
            }
            SendFailed::Ask(e) => format!("the kernel would not ask for a confirmation code ({e})"),
            SendFailed::NoCode(e) => format!("no confirmation code was typed ({e})"),
            SendFailed::Code(code::Refused::Empty) => "no confirmation code was typed".into(),
            SendFailed::Code(code::Refused::NotSixDigits) => {
                "the confirmation code is six digits; nothing was sent".into()
            }
            SendFailed::NotApproved(e) => {
                format!("that is not the code the console showed; nothing was sent ({e})")
            }
            SendFailed::Call(e) => format!("the receipt carrier did not answer ({e})"),
            SendFailed::Carrier(s) => format!("{} ({s})", words(*s)),
            SendFailed::Digest => "the carrier named another receipt; nothing more was done".into(),
            SendFailed::Wait => {
                "the carrier did not finish in time; it may still be sending".into()
            }
        }
    }
}
