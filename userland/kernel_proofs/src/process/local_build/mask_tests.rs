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

//! The mask of the install words (the mask page of the ADR 0006 plan) on
//! the host, as its Kani harnesses prove it
//! (security/local_build/mask_harness.rs), for every holder, starter,
//! namespace and tree over caps, envelopes and member grants: no word holds
//! a cleared bit and no grant inside the bound gives one back. The glue is
//! in mask_glue_tests.rs; the release strip of a tool namespace is in
//! release_mask_tests.rs.

use super::body;
use crate::capabilities::Capability;
use crate::proofs_9::formal_model::grant_rule::grant_decision;
use crate::security::local_build::holder_kind::HolderKind;
use crate::security::local_build::sign_mask::{cleared, words, NAMED};
use crate::security::local_build::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};

const CAPS: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs"
);
const MASK: &str = include_str!("../../../../../src/security/local_build/sign_mask.rs");

const HOLDERS: [Option<HolderKind>; 4] = [
    None,
    Some(HolderKind::LinuxInstall),
    Some(HolderKind::Terminal),
    Some(HolderKind::SpawnProof),
];
const BY: [Option<StartedBy>; 3] = [None, Some(StartedBy::Caller), Some(StartedBy::Kernel)];
const WORDS: [u64; 5] = [0, LOCAL_SIGN, PROCESS_SPAWN, LOCAL_SIGN | PROCESS_SPAWN, u64::MAX];

/// The three words install_caps writes, by the one `words` it calls, under
/// a profile that clears `profile` alone; and the bits the mask took.
fn written(clear: u64, caps: u64, envelope: u64, member: Option<u64>, profile: u64) -> [u64; 4] {
    let w = words(clear, caps, envelope, member, |word| word & profile);
    assert_eq!(w.taken, (caps | envelope) & clear, "a bit taken and not said");
    [w.installed, w.bound, w.declared, w.caps]
}

#[test]
fn no_word_holds_a_cleared_bit_and_no_grant_gives_one_back() {
    for holder in HOLDERS {
        for by in BY {
            for (tool_namespace, tree) in
                [(false, false), (false, true), (true, false), (true, true)]
            {
                let clear = cleared(holder, by, tool_namespace, tree);
                let caller = by == Some(StartedBy::Caller);
                let release = tool_namespace && !cfg!(feature = "nonos-dev-attest");
                let sign = release || (!caller && (holder.is_none() || tool_namespace));
                assert_eq!(clear & LOCAL_SIGN != 0, sign, "{holder:?} {by:?} {tool_namespace}");
                assert_eq!(clear & PROCESS_SPAWN != 0, release || (!caller && tree), "{by:?}");
                assert_eq!(clear & !(LOCAL_SIGN | PROCESS_SPAWN), 0);
                for (caps, envelope) in WORDS.iter().flat_map(|c| WORDS.map(|e| (*c, e))) {
                    for member in [None, Some(0), Some(u64::MAX)] {
                        let w = written(clear, caps, envelope, member, u64::MAX);
                        assert!(w.iter().all(|word| word & clear == 0), "{w:x?}");
                        assert_eq!(w[0] & !w[1], 0, "the installed word outside the bound");
                        for bit in
                            [LOCAL_SIGN, PROCESS_SPAWN].into_iter().filter(|b| clear & b != 0)
                        {
                            assert!(!grant_decision(Some(u64::MAX), Some(w[1]), u64::MAX, bit));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_install_role_spec_with_no_holder_loses_local_sign() {
    // Every field of the install role, its name or the name of the
    // Terminal, asks for nothing the mask reads: only the token keeps it.
    let w = written(cleared(None, None, false, false), u64::MAX, u64::MAX, None, u64::MAX);
    assert!(w.iter().all(|word| word & LOCAL_SIGN == 0));
    let head = "pub fn cleared(\n    kind: Option<HolderKind>,\n    tool: Option<StartedBy>,\n    \
                tool_namespace: bool,\n    tree: bool,\n) -> u64 {";
    assert!(MASK.contains(head), "the mask takes another input");
    let f = body(CAPS, "pub(super) fn install_caps(");
    for name in [".name", "spec", "&str"] {
        assert!(!f.contains(name), "the mask keys on a name: {name}");
    }
}

#[test]
fn each_cap_deny_line_names_the_bit_it_took() {
    for (bit, name) in NAMED {
        assert_eq!(Capability::from_bit(bit).map(|c| c.as_str()), Some(name), "{bit:x}");
    }
    let every = NAMED.iter().fold(0, |all, (bit, _)| all | bit);
    assert_eq!(every, cleared(None, None, true, true), "a bit the mask takes with no name");
}
