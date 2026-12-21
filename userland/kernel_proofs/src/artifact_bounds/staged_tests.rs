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

//! The broker load staged in frames (ADR 0004, checks page): its image is
//! made from the run alone, steps 10 to 12, from the digest its stage took a
//! unit at a time over that very run (steps 9 and 10). The order of the steps
//! runs in `stage_books/sequence_tests.rs` over `sequence.rs` itself; what is
//! held here is what each kernel step asks inside, where a host cannot run it.

use super::measured_tests::{only, read, SPAWN};

const STAGED: &str = "syscall/microkernel/capsule_load/staged/";
const STAGING: &str = "security/capsule_attest/image/staging.rs";

fn order(path: &str, steps: &[&str]) {
    let src = read(path);
    let at = |s: &str| src.find(s).unwrap_or_else(|| panic!("{path}: no {s}"));
    for pair in steps.windows(2) {
        assert!(at(pair[0]) < at(pair[1]), "{path}: {} before {}", pair[0], pair[1]);
    }
}

#[test]
fn a_staged_image_is_made_by_the_stage_of_the_broker_load_alone() {
    only("MeasuredImage::staged(", &[&format!("{STAGED}over_run.rs")]);
    only("Staging::default(", &[&format!("{STAGED}stage_in.rs")]);
    only(".hash_to(", &[&format!("{STAGED}stage_in.rs")]);
    let staging = read(STAGING);
    assert!(staging.contains("let whole = over == Some((run.as_ptr().addr(), run.len()));"));
    assert!(staging.contains("(whole && hashed == run.len())"), "hashed whole");
    assert!(staging.contains("pub struct Staging {\n    hasher:"), "its fields private");
    assert!(
        staging.contains(".then(|| Self { bytes: run, digest: *hasher.finalize().as_bytes() })")
    );
}

/// Minor 3 of the hostile review: step 6 runs the manifest checks, the start
/// environment of the arguments, the trust anchor and the boot profile, and
/// hands the start what it read; no start runs without them (`Cleared`).
#[test]
fn step_six_refuses_on_the_records_alone_and_hands_the_start_what_it_read() {
    let staged = format!("{SPAWN}from_vfs/load/staged.rs");
    order(
        &staged,
        &[
            "pub(crate) fn refusals(",
            "decode_manifest(records.manifest)",
            "named(&manifest, requested_caps, on_behalf_of)?;",
            "super::args::argv_of(records.args)?;",
            "super::trust::trust()?;",
            "profile_check(named.service.0)",
            "Ok(Cleared { trust, argv })",
            "pub(crate) fn start(",
            "let Cleared { trust, argv } = cleared;",
            "spawn_staged(image, &spec, staged, &trust, now_ms, on_behalf_of, argv)",
        ],
    );
    let src = read(&staged);
    assert_eq!(src.matches("trust::trust()").count(), 1, "the trust read once, at step 6");
    assert_eq!(src.matches("argv_of(").count(), 1, "the arguments read once, at step 6");
}

/// Minor 5 of the re-review: the clock the validity of the certificate is
/// read against is read at step 11, never carried from step 6, as the stage
/// between can outlast a certificate.
#[test]
fn the_clock_is_read_at_step_eleven_not_carried_from_step_six() {
    let src = read(&format!("{SPAWN}from_vfs/load/staged.rs"));
    let start = src.find("pub(crate) fn start(").expect("the start");
    assert_eq!(src.matches("now_ms").count(), 3, "bound once, at its read, and used once");
    let read_at = src.find("super::trust::now_ms()").expect("the read");
    assert!(start < read_at && read_at < src.find("spawn_staged(image,").expect("the spawn"));
    assert!(!src.contains("trust_and_now"), "a clock read at step 6");
    let clear = &src[src.find("pub(crate) struct Cleared {").expect("Cleared")..];
    assert!(!clear[..clear.find('}').expect("its end")].contains("now"), "a clock kept");
    let trust = read(&format!("{SPAWN}from_vfs/load/trust.rs"));
    assert!(trust.contains("validity_clock::validity_now_ms(crate::sys::unix_ms())"));
}
