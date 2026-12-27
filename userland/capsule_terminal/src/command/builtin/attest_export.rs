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

//! `attest export FILE`: one file with the kernel's statement, its proof
//! and what this machine says about its boot (NBEX1, `nonos-boot-check`),
//! for `nonos-proof-verify boot FILE --image kernel.bin` on another
//! computer. It reads what this terminal already may: the kernel's root
//! (`MkAttestPolicy`), the hash the loader took of the kernel and its checks
//! (`MkAttestStatus`) and the kernel's proof trailer (`MkBootFacts` selector
//! 1, under AttestRead). It writes a new file and never one already there.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_boot_check::export::{encode, Export};
use nonos_boot_check::statement::{format_of, proof_of};
use nonos_boot_check::{Slot, Statement};
use nonos_libc::boot_facts::{mk_boot_trailer, mk_boot_trailer_len, BOOT_TRAILER_KERNEL};
use nonos_libc::{attest_status_into, mk_attest_policy, AttestStatus, ZK_PATH_ONLY, ZK_STARK};

use super::fs::{abspath, pid};
use crate::command::output::Output;
use crate::term::state::State;

const USAGE: &[u8] = b"usage: attest export FILE";

fn trailer() -> Result<Vec<u8>, String> {
    let n = mk_boot_trailer_len(BOOT_TRAILER_KERNEL);
    if n <= 0 || n > 1 << 20 {
        return Err(format!("the kernel served no proof trailer (code {})", n.min(0)));
    }
    let mut t = vec![0u8; n as usize];
    match mk_boot_trailer(BOOT_TRAILER_KERNEL, &mut t) {
        got if got == n => Ok(t),
        got => Err(format!("the kernel served no proof trailer (code {})", got.min(0))),
    }
}

/// What the machine says of its boot, line by line: stated, not proven.
pub fn facts(att: &AttestStatus) -> String {
    let yes = |b: u8| if b == 1 { "yes" } else { "no" };
    let proof = match att.zk_verified {
        ZK_STARK => "stark",
        ZK_PATH_ONLY => "path only",
        _ => "none",
    };
    let hex: String = att.kernel_blake3.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "kernel signature: {}\nsecure boot: {}\nproof the loader checked: {proof}\n\
         kernel blake3: {hex}\n",
        yes(att.kernel_sig_ok),
        yes(att.secure_boot)
    )
}

fn file() -> Result<Export, String> {
    let root = mk_attest_policy().and_then(|p| p.kernel).map(|t| t.root);
    let root = root.ok_or("the kernel gave no root of its tree")?;
    let mut att = AttestStatus::default();
    if attest_status_into(&mut att) != 0 {
        return Err("the kernel recorded no measured-boot state".into());
    }
    let statement = Statement::new(Slot::Kernel, root, att.kernel_blake3)
        .ok_or("the kernel's root is not a root")?;
    Ok(Export { statement, trailer: trailer()?, facts: facts(&att) })
}

pub fn run(state: &mut State, argv: &[&[u8]]) -> bool {
    let [_, _, name] = argv else {
        Output::new(&mut state.scrollback).writeln(USAGE);
        return false;
    };
    let e = match file() {
        Ok(e) => e,
        Err(why) => {
            Output::new(&mut state.scrollback).writeln(format!("attest: {why}").as_bytes());
            return false;
        }
    };
    let bytes = encode(&e);
    let format = proof_of(Slot::Kernel, &e.trailer).and_then(format_of);
    let (path, owner) = (abspath(state, name), pid(state));
    let said = match vfs::write_new(owner, &path, &bytes) {
        Ok(true) => {
            let format = format.map_or_else(|| String::from("no"), |f| format!("a format {f}"));
            let name = String::from_utf8_lossy(name);
            Output::new(&mut state.scrollback).writeln(
                format!(
                    "attest: wrote {name}: the kernel's statement, {format} proof, {} bytes",
                    bytes.len()
                )
                .as_bytes(),
            );
            format!(
                "check it on another computer: nonos-proof-verify boot {name} --image kernel.bin"
            )
        }
        Ok(false) => String::from("attest: a file of that name is there; nothing was written"),
        Err(why) => format!("attest: not written: {why}"),
    };
    let ok = said.starts_with("check");
    Output::new(&mut state.scrollback).writeln(said.as_bytes());
    ok
}
