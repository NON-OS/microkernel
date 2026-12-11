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

//! The enrollment verbs the build drives, one root and trailers per call.

use crate::io::{die, hash_of, hex, read, write};
use crate::measure::authenticode_of;
use crate::policy::{enroll, Slot};
use crate::transcript::{recompute, render, render_native};

/// Enroll slots, write the root, each trailer and the transcript beside the root.
fn emit(slots: &[Slot], root_out: &str, outs: &[&str], native: bool) {
    if native && !crate::policy::paths_only() {
        die("native boot enrolment requires the development profile");
    }
    let contexts: Vec<(u8, Vec<u8>)> =
        slots.iter().map(|s| s.context()).map(|(k, c)| (k as u8, c)).collect();
    let pad_seed = crate::derive::pad_seed(&contexts);
    let policy = if native {
        crate::native::enroll_native(slots, &pad_seed)
    } else {
        enroll(slots, &pad_seed)
    }
    .unwrap_or_else(|e| die(&format!("enroll: {e}")));
    let transcript = if native {
        render_native(slots, &pad_seed, &policy.root)
    } else {
        render(slots, &pad_seed, &policy.root)
    };
    write(root_out, &policy.root);
    write(&format!("{root_out}.transcript"), transcript.as_bytes());
    for (out, trailer) in outs.iter().zip(&policy.trailers) {
        write(out, trailer);
    }
    println!("enrolled {} slots under root {}", slots.len(), hex(&policy.root));
}

/// Enrol the kernel measurement under the selected proof format.
pub fn kernel(image: &str, root_out: &str, trailer_out: &str, native: bool) {
    emit(&[Slot::Kernel(hash_of(image))], root_out, &[trailer_out], native);
}

/*
 * The bootloader gets a tree of its own, under its Authenticode digest. It cannot
 * share those of the kernel: the bootloader embeds the kernel root, so its measurement
 * would depend on a root that depends on it. The release signs this root in
 * boot_root.approval, and the anonymous proof opens it beside those of the kernel.
 */
pub fn bootloader(image: &str, root_out: &str, trailer_out: &str, native: bool) {
    emit(&[Slot::Bootloader(authenticode_of(image))], root_out, &[trailer_out], native);
}

/// The Apple first stage, under the measurement it takes of itself
/// (nonos_boot_measure::apple_stage): a tree of its own, as the bootloader.
pub fn apple_stage1(elf: &str, raw: &str, root_out: &str, trailer_out: &str) {
    let m = crate::apple_stage::of(&read(raw), &read(elf))
        .unwrap_or_else(|e| die(&format!("{elf}: {e}")));
    println!("apple stage1 measurement {}", hex(&m));
    emit(&[Slot::Bootloader(m)], root_out, &[trailer_out], false);
}

/// Each spec is `CAPS:image:path`, CAPS the granted capability word in hex.
pub(crate) fn spec(s: &str) -> (u64, &str, &str) {
    let p: Vec<&str> = s.splitn(3, ':').collect();
    let [caps, image, path] = p.as_slice() else {
        die(&format!("bad spec {s}, want CAPS:image:path"))
    };
    let caps = u64::from_str_radix(caps.trim_start_matches("0x"), 16)
        .unwrap_or_else(|_| die(&format!("bad capability word {caps}")));
    (caps, image, path)
}

pub fn capsules(root_out: &str, specs: &[String]) {
    let parsed: Vec<_> = specs.iter().map(|s| spec(s)).collect();
    let slots: Vec<Slot> =
        parsed.iter().map(|(c, img, _)| Slot::Capsule(hash_of(img), *c)).collect();
    let outs: Vec<&str> = parsed.iter().map(|(_, _, o)| *o).collect();
    emit(&slots, root_out, &outs, false);
}

pub fn recompute_file(path: &str) {
    let text = String::from_utf8(read(path)).unwrap_or_else(|_| die("transcript is not text"));
    match recompute(&text) {
        Ok(root) => println!("root {} reproduced from {path}", hex(&root)),
        Err(e) => die(&format!("transcript {path}: {e}")),
    }
}
