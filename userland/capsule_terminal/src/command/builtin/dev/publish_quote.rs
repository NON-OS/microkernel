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
//! The quote of `nonos dev publish` (ADR 0003). Before the ask, the keyring
//! has the kernel quote the receipt of the build for this machine, keeps
//! the quoted receipt and answers its hash, which the proposal names as
//! anchor 3. Once the person approved on the strip, the quoted receipt is
//! written to out/NAME.receipt, and the sealed index to out/NAME.listing,
//! before the listing goes to the market: those two, the program and its
//! trailer are what another machine is handed (`nonos dev import`). A
//! machine without a TPM lists for itself only, and the line says so.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_dev::layout;
use nonos_devkey::quote_wire::Quote;

use super::super::fs::{abspath, pid};
use super::devkey::ENODEV;
use super::publish_job::listed;
use super::publish_read::Read;
use crate::command::output::Output;
use crate::term::state::State;

/// Where the quoted receipt and the sealed index are written once the
/// person approved.
pub struct Kept {
    owner: u32,
    at: Vec<u8>,
    listing: Vec<u8>,
}

/// The kept hash and where its receipt goes; None with no TPM here, after
/// the line saying so; the line of the refusal for anything else.
pub(super) fn ask(
    state: &mut State,
    r: &Read,
    name: &str,
) -> Result<Option<([u8; 32], Kept)>, String> {
    let caps = r.manifest.required;
    let q = Quote { app: name.as_bytes(), caps, receipt: &r.receipt, trailer: &r.trailer };
    match super::devkey::quote(&q) {
        Ok(hash) => {
            let at = abspath(state, format!("{name}/{}", layout::receipt(name)).as_bytes());
            let listing = abspath(state, format!("{name}/{}", layout::listing(name)).as_bytes());
            Ok(Some((hash, Kept { owner: pid(state), at, listing })))
        }
        Err(ENODEV) => {
            let line =
                format!("nonos dev publish: no TPM here; {name} is listed for this machine only");
            Output::new(&mut state.scrollback).writeln(line.as_bytes());
            Ok(None)
        }
        Err(-11) => {
            Err(String::from("nonos dev publish: a quote was made a moment ago; try shortly"))
        }
        Err(-13) => Err(format!(
            "nonos dev publish: {name} has not run this boot; run nonos dev run {name}"
        )),
        Err(_) => Err(format!("nonos dev publish: no quote of {name} was made; nothing signed")),
    }
}

/// The quoted receipt and the sealed index written, then the index handed
/// to the market.
pub(super) fn list(
    out: &mut Output<'_>,
    name: &str,
    key: &[u8; 32],
    index: &[u8],
    kept: Option<&Kept>,
) -> i32 {
    if let Some(k) = kept {
        let written = super::devkey::quoted_receipt()
            .map_err(|_| "the keyring gave no quoted receipt")
            .and_then(|receipt| vfs::write_file(k.owner, &k.at, &receipt))
            .and_then(|()| vfs::write_file(k.owner, &k.listing, index));
        if let Err(why) = written {
            out.writeln(format!("nonos dev publish: {why}; {name} was not listed").as_bytes());
            return 1;
        }
    }
    listed(out, name, key, index)
}
