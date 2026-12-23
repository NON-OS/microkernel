// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Which kernels still boot after an update, boot by boot, over the TPM of
//! scripted_tpm.rs and a floor shadow the kernel raises once it is up.

use crate::menu::types::SecurityMode::{self, *};
use crate::scripted_policy::{covering, raise, read, HERE};
use crate::scripted_tpm::Tpm;
use crate::security::anti_rollback::{floor_rule, raise_target, Floor};
use crate::security::tpm_nv::pair_read::PairRead;

struct Machine {
    tpm: Tpm,
    shadow: Option<u64>,
    mode: SecurityMode,
}

impl Machine {
    /// Standard or `mode`, with release 3 up and running.
    fn at_three(mode: SecurityMode, shadow: Option<u64>) -> Self {
        let mut m = Machine { tpm: Tpm::new(HERE), shadow, mode };
        assert!(m.boot(3, shadow.is_some()));
        assert!(m.boot(3, shadow.is_some()));
        assert_eq!(m.tpm_floor(), 3);
        m
    }

    fn tpm_floor(&mut self) -> u64 {
        match read(&mut self.tpm, &covering(HERE)) {
            PairRead::Floor { floor, .. } => floor,
            other => panic!("{other:?}"),
        }
    }

    /// Whether the loader starts a kernel of `index`; `up`: that kernel then
    /// opens the data volume and records its index there.
    fn boot(&mut self, index: u64, up: bool) -> bool {
        let needs = self.mode.requires_tpm();
        let Floor::Held(floor) = floor_rule(Some(self.tpm_floor()), self.shadow, needs) else {
            panic!("the TPM gave a floor")
        };
        if index < floor {
            return false;
        }
        assert!(raise(&mut self.tpm, &covering(HERE), raise_target(self.shadow, index, needs)));
        if up {
            self.shadow = self.shadow.max(Some(index));
        }
        true
    }
}

#[test]
fn an_update_that_never_comes_up_leaves_the_kernel_before_it_bootable() {
    let mut m = Machine::at_three(Standard, Some(0));
    assert!(m.boot(4, false) && m.boot(4, false));
    assert_eq!(m.tpm_floor(), 3);
    assert!(m.boot(3, true), "back to the release that works");
}

#[test]
fn an_update_that_came_up_once_closes_the_way_back() {
    let mut m = Machine::at_three(Standard, Some(0));
    assert!(m.boot(4, true));
    assert!(!m.boot(3, true), "the shadow refuses it from the next boot");
    assert!(m.boot(4, true));
    m.shadow = Some(0);
    assert!(!m.boot(3, true), "and the TPM from the second, whatever the disk says");
}

#[test]
fn without_a_shadow_or_on_a_profile_that_needs_the_tpm_the_floor_rises_at_once() {
    let mut m = Machine::at_three(Standard, None);
    assert!(m.boot(4, false));
    assert_eq!(m.tpm_floor(), 4);
    for mode in [Hardened, NetworkIsolated] {
        let mut m = Machine::at_three(mode, Some(0));
        assert!(m.boot(4, false));
        assert_eq!(m.tpm_floor(), 4, "{mode:?}");
    }
}

#[test]
fn a_shadow_somebody_wrote_never_lifts_the_tpm_above_the_signed_index() {
    for (shadow, target) in [(0, 0), (3, 3), (4, 4), (5, 4), (u64::MAX, 4)] {
        assert_eq!(raise_target(Some(shadow), 4, false), target);
    }
}

/// The power goes at any command of the raise after a good boot.
#[test]
fn a_raise_cut_off_ends_on_the_next_boot_and_refuses_the_older_one_meanwhile() {
    for left in 0..60 {
        let mut m = Machine::at_three(Standard, Some(0));
        assert!(m.boot(5, true));
        m.tpm.left = Some(left);
        let _ = raise(&mut m.tpm, &covering(HERE), raise_target(m.shadow, 5, false));
        m.tpm.left = None;
        assert!((3..=5).contains(&m.tpm_floor()));
        assert!(!m.boot(4, false), "cut after {left}");
        assert!(m.boot(5, true));
        assert_eq!(m.tpm_floor(), 5);
    }
}

#[test]
fn the_loader_raises_to_the_target_and_hands_the_index_on() {
    let commit = include_str!("../../src/boot/crypto/rollback/commit.rs");
    assert!(commit.contains("commit_floor(st.boot_services(), &p, target, shadow)"));
    assert!(commit.contains("Some(rollback_index)"));
}
