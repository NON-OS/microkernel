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

//! The mask of the install words and the one arithmetic of the words
//! install_caps.rs writes (src/security/local_build/sign_mask.rs `words`,
//! called as the kernel calls it), for every caps, envelope,
//! member grants, boot profile, holder, tool, namespace and tree: LocalSign
//! is in none of the three words without a holder or a Caller start,
//! ProcessSpawn in none of them for a tree namespace without a Caller
//! start, neither bit in a tool namespace of a release kernel, and no grant
//! inside the bound gives a cleared bit back. The host
//! tests and the glue are in process/local_build/mask_tests.rs.

use super::grant_rule::grant_decision;
use super::holder_kind::HolderKind;
use super::sign_mask::{cleared, words};
use super::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};

fn any_holder() -> Option<HolderKind> {
    let shape: u8 = kani::any();
    kani::assume(shape < 4);
    match shape {
        0 => None,
        1 => Some(HolderKind::LinuxInstall),
        2 => Some(HolderKind::Terminal),
        _ => Some(HolderKind::SpawnProof),
    }
}

fn any_by() -> Option<StartedBy> {
    let shape: u8 = kani::any();
    kani::assume(shape < 3);
    match shape {
        0 => None,
        1 => Some(StartedBy::Caller),
        _ => Some(StartedBy::Kernel),
    }
}

/// The installed word, the grant bound and the declared word install_caps
/// writes, from `words`; the boot profile only clears bits, so any
/// `profile` word stands for it.
fn written(clear: u64, caps: u64, envelope: u64, member: Option<u64>, profile: u64) -> [u64; 3] {
    let w = words(clear, caps, envelope, member, |word| word & profile);
    assert!(w.taken == (caps | envelope) & clear);
    assert!(w.caps & clear == 0 && w.installed & !w.bound == 0);
    [w.installed, w.bound, w.declared]
}

#[kani::proof]
fn no_word_holds_a_cleared_bit_and_no_grant_gives_one() {
    let (holder, by) = (any_holder(), any_by());
    let (tool_namespace, tree): (bool, bool) = (kani::any(), kani::any());
    let clear = cleared(holder, by, tool_namespace, tree);
    let (caps, envelope, profile): (u64, u64, u64) = (kani::any(), kani::any(), kani::any());
    let member: Option<u64> = kani::any();
    let w = written(clear, caps, envelope, member, profile);
    let caller = by == Some(StartedBy::Caller);
    if holder.is_none() && !caller {
        assert!(w.iter().all(|word| word & LOCAL_SIGN == 0));
    }
    if tree && !caller {
        assert!(w.iter().all(|word| word & PROCESS_SPAWN == 0));
    }
    assert!(w.iter().all(|word| word & clear == 0));
    let (held, admin, mask): (u64, u64, u64) = (kani::any(), kani::any(), kani::any());
    kani::assume(mask & clear != 0);
    assert!(!grant_decision(Some(held), Some(w[1]), admin, mask));
}

#[kani::proof]
fn a_caller_start_keeps_both_bits_and_the_mask_takes_no_other() {
    let (holder, by) = (any_holder(), any_by());
    let (tool_namespace, tree): (bool, bool) = (kani::any(), kani::any());
    let clear = cleared(holder, by, tool_namespace, tree);
    assert!(clear & !(LOCAL_SIGN | PROCESS_SPAWN) == 0);
    // Without nonos-dev-attest a tool namespace loses both, whoever started it.
    let release = tool_namespace && !cfg!(feature = "nonos-dev-attest");
    if release {
        assert!(clear == LOCAL_SIGN | PROCESS_SPAWN);
    }
    if by == Some(StartedBy::Caller) && !release {
        assert!(clear == 0);
    }
    if holder.is_some() && !tool_namespace && !tree {
        assert!(clear == 0);
    }
}
