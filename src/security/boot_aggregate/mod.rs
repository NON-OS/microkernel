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

//! The boot aggregate: one proof over every capsule manifest the kernel
//! carries, checked once before init (rule.rs). The verdict, its format, its
//! conjectured bits and its timings are kept for `MkBootAggregate`
//! (record.rs). Built in with `nonos-boot-aggregate`, which the development
//! twin turns on: such a kernel refuses to boot without its aggregate. A
//! kernel without the feature reports unproven, and so does a capsule-blobs
//! kernel, whose capsule pieces are linked after the compile, so no proof
//! over them can be built into it; it says so at boot. A release kernel with
//! the feature passes only a root its trust anchor signed for its manifests
//! (release.rs, signed.rs).

pub mod record;
pub mod rule;
pub mod signed;

#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
mod check;
#[cfg(all(
    feature = "nonos-boot-aggregate",
    feature = "nonos-release",
    not(feature = "nonos-capsule-blobs")
))]
mod release;
#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
mod run;
#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
mod timed;
#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
mod set {
    include!(concat!(env!("OUT_DIR"), "/boot_aggregate_set.rs"));
}

use record::{encode, encode_root, Taken, RECORD_LEN, ROOT_DEV_EMBEDDED, ROOT_RELEASE_SIGNED};
use rule::{Refusal, Verdict};
use signed::SignedRefusal;

static KEPT: spin::Once<[u8; RECORD_LEN]> = spin::Once::new();

/// The root a verdict of this kernel is judged under: a release kernel's is
/// signed by its trust anchor (release.rs).
const ROOT_KIND: u8 =
    if cfg!(feature = "nonos-release") { ROOT_RELEASE_SIGNED } else { ROOT_DEV_EMBEDDED };

/// The kept record; NOT_YET before the check has run.
pub fn record() -> [u8; RECORD_LEN] {
    KEPT.get().copied().unwrap_or_else(|| encode(None, Taken::default()))
}

/// Check the aggregate once, keep the verdict and say it; a refusal stops the
/// boot before init with the reason on the screen.
pub fn before_init() {
    #[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
    let (verdict, taken) = run::run();
    #[cfg(all(feature = "nonos-boot-aggregate", feature = "nonos-capsule-blobs"))]
    crate::sys::boot_log::warn("Capsule pieces linked after the compile: no boot aggregate");
    #[cfg(any(not(feature = "nonos-boot-aggregate"), feature = "nonos-capsule-blobs"))]
    let (verdict, taken) = (Verdict::Unproven, Taken::default());
    KEPT.call_once(|| encode_root(Some(verdict), taken, ROOT_KIND));
    let log = crate::sys::boot_log::ok;
    match verdict {
        Verdict::Passed { .. } if cfg!(feature = "nonos-release") => {
            log("AGGREGATE", "capsule manifests proved; release root, signed")
        }
        Verdict::Passed { .. } => log("AGGREGATE", "capsule manifests proved; dev root, embedded"),
        // A kernel built without the check has nothing to say at each boot: the
        // record tells who asks, and the spawn gates check every capsule.
        Verdict::Unproven => {}
        Verdict::Refused(why) => {
            crate::sys::boot_log::error("Boot aggregate refused: init is not started");
            crate::boot::stop("Boot aggregate refused", reason(why))
        }
    }
}

fn reason(why: Refusal) -> &'static str {
    match why {
        Refusal::Proof => "the proof does not hold under the root built in",
        Refusal::Count => "the proof covers another number of capsule manifests",
        Refusal::Digest(_) => "a capsule manifest is not the one the proof covers",
        Refusal::Missing => "the kernel was built to check an aggregate and carries none",
        Refusal::Release(why) => released(why),
    }
}

fn released(why: SignedRefusal) -> &'static str {
    match why {
        SignedRefusal::Unsigned => "the aggregate root of this release kernel was never signed",
        SignedRefusal::Malformed => "the signed aggregate root this kernel carries is malformed",
        SignedRefusal::Root => "the signed record names another aggregate root",
        SignedRefusal::Set => "the signed record names other capsule manifests",
        SignedRefusal::Epoch => "the signed record is for another epoch of the trust anchor",
        SignedRefusal::Signature => {
            "the aggregate root is not signed by both keys of the trust anchor"
        }
    }
}
