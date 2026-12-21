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

//! Compile-time refusals for the lab and development profiles. lib.rs
//! declares this module in every build, so each refusal holds in all of them.

// Raw network access lets a capsule scan the network it sits on and read
// other hosts' frames (src/kernel_core/process_spawn/capsule_spawn/runner/
// lab_net.rs). A lab image may grant it; a release never. Every desktop
// kernel carries nonos-production as its spawn posture, so a lab image is a
// development twin of one (nonos-dev-attest with nonos-dev-twin), as the nsh
// twin is; a production kernel that is not one, and any release
// kernel, refuses it. A development twin is never a distributed
// image: nonos-dev-attest gives its kernel a trailer with the Merkle path and
// no STARK proof, which only the dev-qemu loader takes. A standard or
// production loader cannot be built with dev-attest (nonos-bootloader/src/
// lib.rs), and without it refuses a path-only trailer before the kernel runs
// (image_format/validate/image.rs, kernel_verify/trailer.rs).
#[cfg(all(
    feature = "nonos-lab-raw-net",
    any(
        feature = "nonos-release",
        all(feature = "nonos-production", not(feature = "nonos-dev-attest"))
    )
))]
compile_error!(
    "nonos-lab-raw-net lets a capsule put hand-built packets on the wire and \
     read every frame the card hears; it is for lab images and never part of a release."
);

// nonos-production is not enough to tell: every desktop profile carries it,
// and a development twin is that the kernel of the profile with nonos-dev-attest
// added. nonos-release marks the images the seal may seal for release.
#[cfg(all(feature = "nonos-release", feature = "nonos-dev-attest"))]
compile_error!(
    "nonos-dev-attest admits older v4 capsule trailers and loader slots without a \
     STARK proof; it is for development images and never part of a release build."
);

// A production kernel with nonos-dev-attest admits capsules on their path
// alone. Only the development twin pairs them, and it says so with
// nonos-dev-twin; any other pairing is a mistake and does not compile
// (NKA-2026-026).
#[cfg(all(
    feature = "nonos-production",
    feature = "nonos-dev-attest",
    not(feature = "nonos-dev-twin")
))]
compile_error!(
    "nonos-dev-attest beside nonos-production admits capsules without their STARK \
     proof; only the development twin pairs them, with nonos-dev-twin."
);

// Test-only features never reach a release image (NKA-2026-146): each one
// injects input, traces to the serial line, runs a self-test from the kernel
// or stages loads before a booted round (ADR 0004). tools/nix/config.nix
// (testOnlyFeatures) refuses the same list for every profile resolved with
// a release loader, before anything is built.
#[cfg(all(
    feature = "nonos-release",
    any(
        feature = "input-probe-inject",
        feature = "dbg-ring",
        feature = "heap-track",
        feature = "nonos-user-entry-proof",
        feature = "nonos-capsule-input-probe",
        feature = "nonos-tool-selftest",
        feature = "nonos-staged-load",
        feature = "nonos-capsule-stage-reaper"
    )
))]
compile_error!(
    "a test-only feature (input-probe-inject, dbg-ring, heap-track, \
     nonos-user-entry-proof, nonos-capsule-input-probe, nonos-tool-selftest, \
     nonos-staged-load, nonos-capsule-stage-reaper) is never part of a release build."
);

#[cfg(not(any(feature = "crypto-ed25519-int", feature = "crypto-ed25519-dalek")))]
compile_error!(
    "The production Ed25519 verifier is disabled. \
     Enable the \"crypto-ed25519-int\" or \"crypto-ed25519-dalek\" feature \
     to meet the kernel crypto profile."
);
