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

//! Proving a program before running it. A proof this family has had the
//! kernel accept is answered from attest_seen.rs instead of hashed again.
//! One file runs with no proof: what a toolchain image's run made in its
//! own folders, in the box that made it.

use alloc::vec::Vec;

use nonos_libc::CapsuleVerifySummary;

use crate::linux::file::{key, store_read};

use super::attest_drive;
use super::attest_local;
use super::attest_paths::beside;
use super::attest_publisher;
use super::attest_seen;
use super::attest_words as words;

/// A certificate, manifest and trailer are small; a refusal to read one
/// of this size is a malformed artifact rather than a large one.
const MAX_ARTIFACT: u32 = 1 << 22;

pub fn verify(path: &[u8], image: &[u8]) -> Result<CapsuleVerifySummary, &'static str> {
    // A file of the packages drive is proved by the kernel from the drive
    // itself; nothing beside it is asked for.
    if crate::linux::file::is_pkg(path) {
        return attest_drive::verify(path, image);
    }
    // What a toolchain image's run made in its own folders runs there: no
    // proof is asked, for the box is what holds it (app/made_here.rs).
    if crate::linux::app::made_here(path) {
        return Ok(CapsuleVerifySummary::zeroed());
    }
    let trailer = fetch(path, b".zk_trailer.bin").ok_or(words::NO_TRAILER)?;
    let publisher = match fetch(path, b".nonos_id_cert.bin") {
        Some(cert) => Some((cert, fetch(path, b".manifest.bin").ok_or(words::NO_MANIFEST)?)),
        None => None,
    };
    let held = publisher.as_ref().map(|(c, m)| (&c[..], &m[..]));
    let seen = attest_seen::key(image, &trailer, held);
    if let Some(summary) = attest_seen::known(&seen) {
        return Ok(summary);
    }
    let summary = match held {
        Some((cert, manifest)) => attest_publisher::verify(image, cert, manifest, &trailer)?,
        None => attest_local::verify(image, &trailer).map_err(|why| {
            if why == attest_local::NOT_ALLOWED {
                words::NO_CERT
            } else {
                why
            }
        })?,
    };
    attest_seen::accepted(seen, summary);
    Ok(summary)
}

/// The proof sits beside the program, inside the same root, so the suffix is
/// appended to the guest-visible path and the whole thing is confined once.
fn fetch(path: &[u8], suffix: &[u8]) -> Option<Vec<u8>> {
    let at = beside(path, suffix);
    store_read(&key(&at), MAX_ARTIFACT).ok()
}
