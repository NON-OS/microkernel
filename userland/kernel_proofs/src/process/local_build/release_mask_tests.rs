// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The release strip in the mask of the install words (the release mask
//! page of the ADR 0006 plan), as the kernel builds it: without
//! nonos-dev-attest every process of a tool namespace loses LocalSign and
//! ProcessSpawn from its caps, grant bound and declared word, whoever
//! started it, with a tool tree or none, so no grant gives either back. Any
//! other namespace, and every process of a development kernel, is masked
//! as unit 4b masked it. Run with and without nonos-dev-attest.

#[cfg(not(feature = "nonos-dev-attest"))]
use crate::proofs_9::formal_model::grant_rule::grant_decision;
use crate::security::local_build::holder_kind::HolderKind;
use crate::security::local_build::sign_mask::{cleared, words, Words};
use crate::security::local_build::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};
use crate::userspace::tool_capsules::release_strip::RELEASE_STRIPPED;

const PAIR: u64 = LOCAL_SIGN | PROCESS_SPAWN;
const HOLDERS: [Option<HolderKind>; 4] = [
    None,
    Some(HolderKind::LinuxInstall),
    Some(HolderKind::Terminal),
    Some(HolderKind::SpawnProof),
];
const BY: [Option<StartedBy>; 3] = [None, Some(StartedBy::Caller), Some(StartedBy::Kernel)];

/// The mask of unit 4b, with no release strip: what a development kernel
/// keeps, and what a release kernel keeps outside a tool namespace.
fn unit_4b(kind: Option<HolderKind>, by: Option<StartedBy>, tool_ns: bool, tree: bool) -> u64 {
    if by == Some(StartedBy::Caller) {
        return 0;
    }
    let sign = if kind.is_none() || tool_ns { LOCAL_SIGN } else { 0 };
    sign | if tree { PROCESS_SPAWN } else { 0 }
}

/// Each holder, starter, namespace and tree, with its mask.
fn each(check: impl Fn(Option<HolderKind>, Option<StartedBy>, bool, bool, u64)) {
    for kind in HOLDERS {
        for by in BY {
            for (tool_ns, tree) in [(false, false), (false, true), (true, false), (true, true)] {
                check(kind, by, tool_ns, tree, cleared(kind, by, tool_ns, tree));
            }
        }
    }
}

/// The words of a start that asks every bit, its envelope every bit.
fn all_of(clear: u64) -> Words {
    words(clear, u64::MAX, u64::MAX, None, |word| word)
}

#[test]
fn the_pair_the_mask_strips_is_that_of_the_release_strip() {
    assert_eq!(RELEASE_STRIPPED, PAIR);
}

#[cfg(not(feature = "nonos-dev-attest"))]
#[test]
fn a_release_kernel_takes_both_bits_from_every_word_of_a_tool_namespace() {
    each(|kind, by, tool_ns, tree, clear| {
        if !tool_ns {
            assert_eq!(clear, unit_4b(kind, by, tool_ns, tree), "{kind:?} {by:?} {tree}");
            return;
        }
        assert_eq!(clear, PAIR, "{kind:?} {by:?} {tree}");
        let w = all_of(clear);
        for word in [w.caps, w.installed, w.bound, w.declared] {
            assert_eq!(word & PAIR, 0, "{kind:?} {by:?} {tree}: {word:x}");
        }
        assert_eq!(w.taken, PAIR);
        for bit in [LOCAL_SIGN, PROCESS_SPAWN] {
            assert!(!grant_decision(Some(u64::MAX), Some(w.bound), u64::MAX, bit));
        }
    });
}

#[cfg(not(feature = "nonos-dev-attest"))]
#[test]
fn libc_test_on_release_holds_no_process_spawn_by_either_route() {
    // Its release manifest: required 0x5D, optional Debug (bit 8) and
    // ProcessSpawn, the ceiling both over 0x15D.
    let envelope = (0x5D | (1 << 8) | PROCESS_SPAWN) & (0x15D | PROCESS_SPAWN);
    // A MkToolRun start, by a caller, asks 0x15D; MkCapsuleLoad installs the
    // envelope and starts no tool. Neither namespace has a tool tree.
    for (by, caps) in [(Some(StartedBy::Caller), 0x15D), (None, envelope)] {
        let w = words(cleared(None, by, true, false), caps, envelope, None, |word| word);
        assert_eq!([w.installed, w.bound, w.declared], [0x15D; 3], "{by:?}");
        assert_eq!(w.taken, PROCESS_SPAWN, "{by:?}");
    }
}

#[cfg(feature = "nonos-dev-attest")]
#[test]
fn a_development_kernel_masks_as_unit_4b_did() {
    each(|kind, by, tool_ns, tree, clear| {
        assert_eq!(clear, unit_4b(kind, by, tool_ns, tree), "{kind:?} {by:?} {tool_ns} {tree}");
        if by == Some(StartedBy::Caller) {
            assert_eq!(all_of(clear).bound & PAIR, PAIR, "a caller start keeps both");
        }
    });
}
