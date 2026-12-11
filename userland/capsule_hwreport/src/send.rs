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

//! `hwreport --send`: seal the receipt, have the kernel show the person a
//! code for its digest on the console alone, take the code they type once,
//! and on a match hand the receipt to nonos.prove.fetch, which sends it
//! over Nym or Tor only after the kernel hands it that approval.

use alloc::format;

use hwreport_seal::digest;
use nonos_libc::{mk_send_consent_ask, mk_send_consent_redeem};

use crate::failed::Failed;
use crate::failed_send::SendFailed;
use crate::pure::code::code;
use crate::{carrier, out, seal, typed};

pub fn send(report: &[u8]) -> Result<(), Failed> {
    let bundle = seal::receipt(report)?;
    let d = digest(&bundle);
    let rc = mk_send_consent_ask(&d);
    if rc != 0 {
        return Err(Failed::Send(SendFailed::Ask(rc)));
    }
    let head: alloc::string::String = d[..8].iter().map(|b| format!("{b:02x}")).collect();
    let ask = format!(
        "hwreport: receipt {head} asks to leave this machine.\n\
         hwreport: type the confirmation code the console shows, then Enter: "
    );
    out::all(ask.as_bytes()).map_err(Failed::Output)?;
    let line = typed::line().map_err(Failed::Send)?;
    let c = code(&line).map_err(|r| Failed::Send(SendFailed::Code(r)))?;
    let rc = mk_send_consent_redeem(&d, c);
    if rc != 0 {
        return Err(Failed::Send(SendFailed::NotApproved(rc)));
    }
    carrier::hand(&bundle, &d).map_err(Failed::Send)?;
    carrier::carried(&d).map_err(Failed::Send)?;
    out::all(format!("hwreport: receipt {head} was sent.\n").as_bytes()).map_err(Failed::Output)
}
