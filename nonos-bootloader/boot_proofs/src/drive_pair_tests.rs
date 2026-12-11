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

//! The data drives' floor pairs (H-55): one per role, beside the boot pair,
//! each defined exactly as the boot pair is but for its indices, with the
//! same authPolicy, so writing one takes the approval of the release as the boot
//! floor does; and begun at boot only once the boot floor is committed.

use crate::security::tpm_nv::pair::{
    counter_public, nv_public, BASE_ATTRIBUTES, BOOT, COUNTER_ATTRIBUTES, DRIVE_MODELS,
    DRIVE_PACKAGES,
};

const OLD_PAIR: [u32; 2] = [0x0100_0020, 0x0100_0021];

#[test]
fn each_role_has_its_own_pair_beside_the_boot_pair() {
    assert_eq!((DRIVE_PACKAGES.counter, DRIVE_PACKAGES.base), (0x0100_0024, 0x0100_0025));
    assert_eq!((DRIVE_MODELS.counter, DRIVE_MODELS.base), (0x0100_0026, 0x0100_0027));
    let mut all: Vec<u32> = OLD_PAIR.to_vec();
    for p in [BOOT, DRIVE_PACKAGES, DRIVE_MODELS] {
        all.push(p.counter);
        all.push(p.base);
    }
    let n = all.len();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), n, "two floors share an index");
}

#[test]
fn only_the_boot_pair_carries_the_old_floor() {
    let migrated = [BOOT, DRIVE_PACKAGES, DRIVE_MODELS]
        .into_iter()
        .filter(|pair| pair.carries_old)
        .map(|pair| pair.counter)
        .collect::<Vec<_>>();
    assert_eq!(migrated, [BOOT.counter]);
}

/// A the public areas of drive pair are the boot pair with the index alone
/// changed: the same attributes and the same authPolicy.
#[test]
fn a_drive_pair_is_defined_as_the_boot_pair_is() {
    let auth = [0x5Au8; 32];
    let boot = counter_public(&auth);
    for p in [DRIVE_PACKAGES, DRIVE_MODELS] {
        let c = nv_public(p.counter, COUNTER_ATTRIBUTES, &auth);
        assert_eq!(&c[..4], &p.counter.to_be_bytes());
        assert_eq!(
            &c[4..],
            &boot[4..],
            "a drive counter differs from the boot counter past its index"
        );
        let b = nv_public(p.base, BASE_ATTRIBUTES, &auth);
        assert_eq!(&b[..4], &p.base.to_be_bytes());
        assert_eq!(&b[6..10], &BASE_ATTRIBUTES.to_be_bytes());
    }
}

const COMMIT: &str = include_str!("../../src/boot/crypto/rollback/commit.rs");
const FLOOR: &str = include_str!("../../src/security/tpm_nv/floor.rs");

#[test]
fn the_drive_floors_begin_after_the_boot_floor_is_committed_and_never_fail_a_boot() {
    let committed = COMMIT.find("if committed {").expect("the commit branch");
    let start =
        COMMIT.find("start_drive_floors(st.boot_services(), &p);").expect("the drive floors");
    let failed = COMMIT.find("super::raise::raise_failed(").expect("the failed branch");
    assert!(committed < start && start < failed);
    let f = &FLOOR[FLOOR.find("pub fn start_drive_floors(").expect("start")..];
    assert!(!f.contains("fatal") && !f.contains("panic!"), "a drive floor fails a boot");
    assert!(f.contains("[(DRIVE_PACKAGES, \"packages\"), (DRIVE_MODELS, \"models\")]"));
}
