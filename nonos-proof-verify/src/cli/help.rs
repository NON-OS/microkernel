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

//! Command line usage.

pub const HELP: &str = "\
nonos-proof-verify: check a NONOS attestation trailer as the gates check it

usage:
  nonos-proof-verify capsule    --root ROOT --image ELF --caps HEX TRAILER...
  nonos-proof-verify kernel     --root ROOT --image IMAGE TRAILER...
  nonos-proof-verify bootloader --root ROOT --image EFI TRAILER...
  nonos-proof-verify transcript TRANSCRIPT [--root ROOT] TRAILER...
  nonos-proof-verify device [--boot-root ROOT] [--kernel-root ROOT] [--nonce HEX] ENTRY...
  nonos-proof-verify boot FILE [--image IMAGE] [--root ROOT]

  capsule      the spawn gate checks the ELF BLAKE3, the capability word
               granted (hex), the policy epoch
  kernel       the loader checks the kernel image BLAKE3 and boot epoch; a whole
               kernel.bin, as IMAGE or as TRAILER, is cut by its footer as the
               loader cuts it
  bootloader   the kernel checks the loader PE Authenticode SHA-256 and boot epoch
  transcript   rebuild the root from a policy transcript (the .transcript the
               enroll tool writes beside every root), then check each trailer
               against the slot its path opens, with no image needed

  device       verify an NZKDPRF1 device proof and any supplied roots or context
  boot         check the NBEX1 file a machine exported of its own kernel or
               loader slot: the statement words against its root and
               measurement, then the trailer as that slot's gate checks it;
               --image measures the kernel.bin or loader here, --root holds
               the root to a file; the facts in it are stated, not proven

options:
  --root ROOT  the 32-byte policy root file to check against; in transcript
               mode, the transcript must be for this root
  --boot-root ROOT, --kernel-root ROOT
               optional 32-byte root files that must match the device entry
  --nonce HEX  optional 64 hex digits that must match the device context
  --json       print the v1 JSON report instead of text; boot prints a
               JSON document of its own
  --allow-dev  also accept a development trailer (the path alone, no STARK);
               it is reported as such and never as a release
  -h, --help   this text (as the command, alone)
  -V, --version

A trailer passes only when its path folds to the root for the measurement and
its STARK proof verifies for the same slot, with the gates' own crates. The
report names the root, and says \"development root, not a release\" for any
root other than the release roots committed in nonos-data/trust/policy.

exit status:
  0  verified: every trailer passed
  1  failed: a trailer, or the transcript, was refused
  2  could not check: a file unreadable, an image unmeasurable, a usage
     error; nothing was verified
";
