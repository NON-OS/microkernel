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

//! `prove [--nonce HEX] [-o FILE]`: the machine proven for a verifier,
//! each step shown as it ends with its time, the bundle checked here as
//! `verify` checks one (verify.rs) and written only once it holds, then one
//! verdict line with the time, the file and the sha256 of the bundle.

use alloc::vec::Vec;

use super::hex::encode;
use super::verify::{report, usage, verdict, FAILED, UNCHECKED, VERIFIED};
use crate::flags::{parse, Spec};
use crate::host::{Host, Proved};
use crate::out::{ShellOut, Tone};

pub fn prove(out: &mut dyn ShellOut, host: &mut dyn Host, w: &[&[u8]]) -> i32 {
    let spec = Spec::new(b"prove", b"").valued(b"o").words(&[b"-nonce"]);
    let parsed = match parse(&spec, w.get(1..).unwrap_or(&[])) {
        Ok(p) if p.operands.is_empty() => p,
        _ => return usage(out, b"usage: prove [--nonce HEX] [-o FILE]"),
    };
    let nonce = match parsed.word(b"-nonce").map(nonce) {
        Some(None) => return usage(out, b"prove: the nonce is 64 hex digits"),
        Some(Some(n)) => Some(n),
        None => None,
    };
    let mut took = 0u64;
    let proved = host.prove(nonce, &mut |name, ms| {
        took = took.saturating_add(ms);
        out.styled(&[(Tone::Quiet, &step(name, ms))]);
    });
    let bundle = match proved {
        Proved::Bundle(b) => b,
        Proved::Failed(why) => return verdict(out, FAILED, &[b"not proven: ", &why[..]].concat()),
        Proved::Refused(why) => {
            return verdict(out, UNCHECKED, &[b"could not prove: ", &why[..]].concat())
        }
    };
    let digest = encode(&nonos_hash::sha256(&bundle));
    let code = report(out, host.verify_bundle(&bundle));
    if code != VERIFIED {
        return verdict(out, code, b"not proven: the bundle did not check on this machine");
    }
    let path = parsed
        .value(b'o')
        .map_or_else(|| [b"machine-proof-", &digest[..16], b".nprf"].concat(), Vec::from);
    if !host.write_file(&path, &bundle) {
        return verdict(out, UNCHECKED, &[b"proven, but could not write ", &path[..]].concat());
    }
    let ms = alloc::format!("{took} ms");
    verdict(
        out,
        VERIFIED,
        &[b"proven in ", ms.as_bytes(), b": ", &path, b" sha256 ", &digest].concat(),
    )
}

/// A step and its time, the name padded so the times line up.
fn step(name: &[u8], ms: u64) -> Vec<u8> {
    let mut line = [b"  ", name].concat();
    line.resize(line.len().max(20), b' ');
    line.extend_from_slice(alloc::format!("{ms:>7} ms").as_bytes());
    line
}

/// 64 hex digits as the 32 bytes of a nonce.
fn nonce(hex: &[u8]) -> Option<[u8; 32]> {
    let mut n = [0u8; 32];
    if hex.len() != 64 {
        return None;
    }
    for (i, pair) in hex.chunks(2).enumerate() {
        let d = |c: u8| (c as char).to_digit(16);
        n[i] = (d(pair[0])? * 16 + d(pair[1])?) as u8;
    }
    Some(n)
}
