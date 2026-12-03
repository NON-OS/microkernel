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

//! Each decision against the model it refines, over every combination of a
//! small domain that still reaches every branch: no label, two distinct
//! labels, and the extremes of the id space.

use super::rule::caps::{
    member_caps, role_word, CORE_EXEC, FOREIGN_EXEC, GRANTABLE, IPC, MEMORY, WB_CEILING,
    WB_ROLE_CAPS, WORKBENCH,
};
use super::rule::label::{spawn_label, SpawnLabel};
use super::rule::mark::needs_mark;
use super::rule::send::{deliverable, may_send};
use super::rule::trailer::{trailer_kind, TrailerKind, MAGIC};

const IDS: [Option<u64>; 5] = [None, Some(0), Some(1), Some(7), Some(u64::MAX)];
const BOOLS: [bool; 2] = [false, true];

/// `unionLabel` and `spawnLabel` from the formal model, `None` for a refusal.
fn model_spawn_label(
    caller: Option<u64>,
    behalf: Option<u64>,
    launch: Option<u64>,
    by_shell: bool,
) -> Option<Option<u64>> {
    let union = match (caller, behalf) {
        (Some(x), Some(y)) => {
            if x == y {
                Some(Some(x))
            } else {
                None
            }
        }
        (Some(x), None) => Some(Some(x)),
        (None, Some(y)) => Some(Some(y)),
        (None, None) => Some(None),
    };
    match union {
        None => None,
        Some(Some(b)) => Some(Some(b)),
        Some(None) => Some(if by_shell { launch } else { None }),
    }
}

fn as_model(l: SpawnLabel) -> Option<Option<u64>> {
    match l {
        SpawnLabel::Refused => None,
        SpawnLabel::Unlabelled => Some(None),
        SpawnLabel::Member(w) => Some(Some(w)),
    }
}

#[test]
fn spawn_label_is_the_model_on_every_input() {
    for c in IDS {
        for b in IDS {
            for l in IDS {
                for s in BOOLS {
                    assert_eq!(
                        as_model(spawn_label(c, b, l, s)),
                        model_spawn_label(c, b, l, s),
                        "{c:?} {b:?} {l:?} {s}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_member_never_spawns_an_unlabelled_child() {
    for c in IDS {
        for b in IDS {
            if c.is_none() && b.is_none() {
                continue;
            }
            for l in IDS {
                for s in BOOLS {
                    assert_ne!(spawn_label(c, b, l, s), SpawnLabel::Unlabelled);
                }
            }
        }
    }
}

#[test]
fn a_member_cannot_move_its_child_to_another_workbench() {
    for l in IDS {
        for s in BOOLS {
            assert_eq!(spawn_label(Some(1), None, l, s), SpawnLabel::Member(1));
            assert_eq!(spawn_label(None, Some(1), l, s), SpawnLabel::Member(1));
        }
    }
}

#[test]
fn two_workbenches_in_one_spawn_are_refused() {
    assert_eq!(spawn_label(Some(1), Some(7), None, true), SpawnLabel::Refused);
    assert_eq!(spawn_label(Some(0), Some(u64::MAX), Some(0), true), SpawnLabel::Refused);
}

#[test]
fn only_the_shell_launches_into_a_workbench() {
    assert_eq!(spawn_label(None, None, Some(7), false), SpawnLabel::Unlabelled);
    assert_eq!(spawn_label(None, None, Some(7), true), SpawnLabel::Member(7));
    assert_eq!(spawn_label(None, None, None, true), SpawnLabel::Unlabelled);
}

#[test]
fn the_role_word_is_the_five_bits_and_nothing_else() {
    assert_eq!(WB_ROLE_CAPS, CORE_EXEC | IPC | MEMORY | FOREIGN_EXEC | WORKBENCH);
    assert_eq!(WB_ROLE_CAPS.count_ones(), 5);
    assert_eq!(WB_CEILING, WB_ROLE_CAPS);
    // LocalSign 33, EnrolDevRoot 27, Network 2, UserFiles 40, Keyring 28.
    for forbidden in [33u32, 27, 2, 40, 28, 7, 9, 23, 24, 26, 30, 31, 35, 42] {
        assert_eq!(WB_ROLE_CAPS & (1u64 << forbidden), 0, "bit {forbidden}");
    }
}

#[test]
fn no_other_role_ever_holds_the_workbench_bit() {
    for req in [0u64, u64::MAX, WORKBENCH, WORKBENCH | IPC, !WORKBENCH] {
        assert_eq!(role_word(false, req) & WORKBENCH, 0, "{req:#x}");
        assert_eq!(role_word(false, req), req & !WORKBENCH);
        assert_eq!(role_word(true, req), WB_ROLE_CAPS);
    }
    assert_eq!(GRANTABLE & WORKBENCH, 0);
}

#[test]
fn a_member_word_stays_inside_ceiling_and_grants() {
    let words = [0u64, u64::MAX, WB_ROLE_CAPS, 1 << 2, 1 << 63, 0x5555_5555_5555_5555];
    for r in words {
        for c in words {
            for g in words {
                let m = member_caps(r, c, g);
                assert_eq!(m & !(c | g), 0, "{r:#x} {c:#x} {g:#x}");
                assert_eq!(m & !r, 0);
                assert_eq!(m, r & (c | g));
            }
        }
    }
}

#[test]
fn a_wider_grant_restores_what_a_narrower_one_cut() {
    let asked = WB_ROLE_CAPS | (1 << 2);
    let narrow = member_caps(asked, WB_CEILING, 0);
    let wide = member_caps(asked, WB_CEILING, 1 << 2);
    assert_eq!(narrow & (1 << 2), 0);
    assert_eq!(wide & (1 << 2), 1 << 2);
}

/// `maySend` with the `send` step's revoked-target precondition.
fn model_may_send(s: Option<u64>, r: Option<u64>, allowed: bool, revoked: bool) -> bool {
    if revoked {
        return false;
    }
    match s {
        None => true,
        Some(b) => r == Some(b) || allowed,
    }
}

#[test]
fn may_send_is_the_model_on_every_input() {
    for s in IDS {
        for r in IDS {
            for a in BOOLS {
                for v in BOOLS {
                    assert_eq!(
                        may_send(s, r, a, v),
                        model_may_send(s, r, a, v),
                        "{s:?} {r:?} {a} {v}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_member_reaches_only_its_own_workbench_or_an_allowed_endpoint() {
    assert!(may_send(Some(1), Some(1), false, false));
    assert!(!may_send(Some(1), Some(7), false, false));
    assert!(!may_send(Some(1), None, false, false));
    assert!(may_send(Some(1), None, true, false));
    assert!(may_send(None, Some(1), false, false));
}

#[test]
fn nothing_reaches_a_revoked_workbench() {
    for s in IDS {
        for r in IDS {
            for a in BOOLS {
                assert!(!may_send(s, r, a, true));
            }
        }
    }
}

#[test]
fn a_message_from_before_a_revoke_is_not_delivered() {
    assert!(deliverable(3, 3));
    assert!(!deliverable(3, 4));
    assert!(!deliverable(u64::MAX, 0));
}

#[test]
fn the_mark_follows_the_label() {
    for o in IDS {
        assert_eq!(needs_mark(o), o.is_some());
    }
}

#[test]
fn only_the_full_magic_reads_as_a_workbench_tag() {
    let mut tag = MAGIC.to_vec();
    tag.extend_from_slice(&[0u8; 64]);
    assert_eq!(trailer_kind(&tag), TrailerKind::Workbench);
    assert_eq!(trailer_kind(&MAGIC), TrailerKind::Workbench);
    for cut in 0..8 {
        assert_eq!(trailer_kind(&MAGIC[..cut]), TrailerKind::Other, "{cut}");
    }
    for i in 0..8 {
        let mut t = MAGIC;
        t[i] ^= 1;
        assert_eq!(trailer_kind(&t), TrailerKind::Other, "byte {i}");
    }
    assert_eq!(trailer_kind(b"NLOCALK1"), TrailerKind::Other);
    assert_eq!(trailer_kind(&[]), TrailerKind::Other);
}
