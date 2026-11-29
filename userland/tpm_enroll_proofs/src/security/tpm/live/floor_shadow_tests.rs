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

//! The floor shadow on a real TPM 2.0 (NKA-2026-006, step 2 of
//! docs/security/rollback-floor-authorisation.md). The platform hierarchy
//! clears the TPM without the owner's authorisation, and a firmware menu
//! offers that to whoever sits at the machine, so the protected pair can
//! start again at 0. The kernel keeps the highest index it accepted in the
//! data volume's key header, the loader reads it back, and the floor is the
//! higher of the two: after a clear an older kernel is still refused.

use super::floor_release::{here, pcr4, policy};
use super::kernel_shadow::raised;
use super::swtpm::Swtpm;
use super::tools::tool;
use crate::loader_floor::floor_rule::{floor_rule, Floor};
use crate::loader_floor::floor_seq::{floor_and_base_with, floor_with, raise_with};
use crate::loader_floor::floor_shadow::shadow;
use crate::security::tpm::boot_reads::rollback_floor;
use crate::security::tpm::transact;

fn submit(cmd: &[u8], out: &mut [u8]) -> Option<usize> {
    // SAFETY: the test's own swtpm, over TCP.
    unsafe { transact(cmd, out) }.ok()
}

/// A key header as the installer writes it, its shadow field unused.
fn key_header() -> [u8; 512] {
    let mut sector = [0x5Au8; 512];
    sector[..8].copy_from_slice(b"NONOSDK1");
    sector[116..128].fill(0);
    sector
}

/// The loader's boot decision for an image at `index`.
fn boots(tpm: Option<u64>, shadow: Option<u64>, index: u64) -> bool {
    match floor_rule(tpm, shadow, false) {
        Floor::Held(f) | Floor::ShadowOnly(f) => index >= f,
        Floor::Unprotected => true,
        Floor::Refuse => false,
    }
}

#[test]
fn a_cleared_tpm_still_refuses_the_kernel_below_the_shadow() {
    let Some(t) = Swtpm::start("a_cleared_tpm_still_refuses_the_kernel_below_the_shadow") else {
        return;
    };
    let p = here(&t);
    assert!(raise_with(submit, &p, 5), "release 5 boots");
    // The kernel, once the volume is open, records what the loader accepted.
    let disk = raised(&key_header(), 5).expect("a key header takes the shadow");
    assert_eq!(shadow(&disk), Some(5), "the loader reads what the kernel wrote");
    assert_eq!(raised(&disk, 4), None, "a shadow is never lowered");

    tool(Some(&t), "tpm2_clear", &["-c", "p"]);
    let p = here(&t);
    let (floor, _) = floor_and_base_with(submit, &p).expect("the pair, defined again");
    assert_eq!(floor, 0, "the clear started the TPM's floor again");
    assert_eq!(floor_rule(Some(floor), shadow(&disk), false), Floor::Held(5));
    assert!(!boots(Some(floor), shadow(&disk), 4), "index 4 is refused");
    assert!(boots(Some(floor), shadow(&disk), 5), "index 5 boots");

    // Index 5 boots, and the loader raises the new pair to it.
    assert!(raise_with(submit, &p, 5));
    assert_eq!(floor_with(submit, &p), Some(5));
    assert_eq!(rollback_floor().ok(), Some(5), "the kernel reads 5");
}

#[test]
fn without_a_tpm_the_shadow_alone_holds_the_floor() {
    let disk = raised(&key_header(), 7).expect("shadow");
    assert_eq!(floor_rule(None, shadow(&disk), false), Floor::ShadowOnly(7));
    assert!(!boots(None, shadow(&disk), 6));
    assert_eq!(floor_rule(None, shadow(&disk), true), Floor::Refuse, "a profile that requires a TPM");
    assert_eq!(floor_rule(None, shadow(&key_header()), false), Floor::Unprotected);
}

/// A boot path the release did not approve fails safe (NKA-2026-006). Its
/// PCR 4 has no approval: the floor still reads and holds, nothing is
/// raised, and the kernel keeps the accepted index in the shadow. The next
/// boot on an approved path raises the TPM floor to that index.
#[test]
fn an_unapproved_boot_path_holds_the_floor_and_an_approved_one_raises_it_to_the_shadow() {
    let Some(t) = Swtpm::start("an_unapproved_boot_path_holds_the_floor") else {
        return;
    };
    let approved_path = pcr4(&t);
    let release = policy(7, &[approved_path]);
    assert!(raise_with(submit, &release, 1), "release 1 boots on the approved path");

    /* Another boot path: firmware tried and failed another option first. */
    tool(Some(&t), "tpm2_pcrextend", &["4:sha256=0000000000000000000000000000000000000000000000000000000000000009"]);
    let other_path = pcr4(&t);
    assert!(!release.approvals.cover(&other_path), "the loader says this PCR 4 has no approval");
    assert!(release.approvals.cover(&approved_path));
    let floor = floor_with(submit, &release).expect("the floor still reads");
    assert_eq!(floor, 1, "and holds");
    assert_eq!(floor_rule(Some(floor), None, false), Floor::Held(1));
    assert!(!raise_with(submit, &release, 2), "release 2 boots, and nothing raises the floor");
    assert_eq!(floor_with(submit, &release), Some(1), "no increment on this path");
    let disk = raised(&key_header(), 2).expect("the kernel records index 2");

    /* The next boot, on an approved path: the release approves this PCR 4
     * too, as it does each boot path it supports. */
    let both = policy(7, &[approved_path, other_path]);
    assert_eq!(floor_rule(floor_with(submit, &both), shadow(&disk), false), Floor::Held(2), "held to the shadow");
    assert!(!boots(floor_with(submit, &both), shadow(&disk), 1), "release 1 is refused");
    assert!(raise_with(submit, &both, shadow(&disk).expect("shadow")), "the TPM floor raised to the shadow");
    assert_eq!(floor_with(submit, &both), Some(2));
}
