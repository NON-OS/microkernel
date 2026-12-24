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

//! The right each object call needs, over every call and every set of
//! rights (core::rendezvous, core::notice, core::life::run, as the kernel
//! calls them): a send and a call need Send; a send carrying a capability
//! needs Send and Grant on the endpoint; a receive needs Receive; a signal
//! Signal and a wait Wait; a copy or mint asks for no right the source
//! lacks. For each call, with the capability holding each subset of the
//! rights its kind has, the call goes ahead exactly when the subset holds
//! what it needs, and otherwise is refused for want of the right and
//! changes nothing. A capability of the other kind, with every right its
//! kind has, is refused for its kind: the bits of a notification's rights
//! are those of an endpoint's, and must never pass for them.

use super::core_rule::ipc::{
    IpcError, Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT,
};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{receive, send};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, CapError, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

/// A calls; B owns the endpoint, its thread blocked receiving with a slot
/// to land a capability in.
const A: u32 = 1;
const KA: usize = 0xA1;
const AT: u32 = 100;
const B: u32 = 2;
const KB: usize = 0xB2;
const BT: u32 = 200;
/// B: its endpoint at 1, the slot it lands a capability in at 5. A: its
/// notification at 2, which a send carries, and at 9 the capability a call
/// goes through, holding the rights under test.
const EP: u32 = 1;
const LAND: u32 = 5;
const NOTE: u32 = 2;
const UNDER: u32 = 9;

const EP_ALL: u16 = RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT;
const NOTE_ALL: u16 = RIGHT_SIGNAL | RIGHT_WAIT;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Send,
    Call,
    SendCarrying,
    Receive,
    Signal,
    Wait,
}

/// Each call, the kind it goes through and the rights it needs.
const TABLE: [(Act, u8, u16); 6] = [
    (Act::Send, KIND_ENDPOINT, RIGHT_SEND),
    (Act::Call, KIND_ENDPOINT, RIGHT_SEND),
    (Act::SendCarrying, KIND_ENDPOINT, RIGHT_SEND | RIGHT_GRANT),
    (Act::Receive, KIND_ENDPOINT, RIGHT_RECV),
    (Act::Signal, KIND_NOTIFICATION, RIGHT_SIGNAL),
    (Act::Wait, KIND_NOTIFICATION, RIGHT_WAIT),
];

fn all(kind: u8) -> u16 {
    if kind == KIND_ENDPOINT {
        EP_ALL
    } else {
        NOTE_ALL
    }
}

/// A world in which A holds, at `UNDER`, a copy of B's endpoint or of its
/// own notification, as `kind` says, with exactly `rights`.
fn world(kind: u8, rights: u16) -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KA, 1 << CLASS_IPC, 16);
    open(&mut h, B, KB, 1 << CLASS_IPC, 16);
    join(&mut h, A, KA, AT);
    join(&mut h, B, KB, BT);
    make(&mut h, B, KB, KIND_ENDPOINT, EP).unwrap();
    make(&mut h, A, KA, KIND_NOTIFICATION, NOTE).unwrap();
    let from = if kind == KIND_ENDPOINT {
        SlotRef { pid: B, handle: EP }
    } else {
        SlotRef { pid: A, handle: NOTE }
    };
    let mut k = h.tables[from.pid as usize].slots[from.handle as usize].unwrap();
    k.rights = rights;
    k.parent = Some(from);
    h.tables[A as usize].slots[UNDER as usize] = Some(k);
    super::core_rule::links::rebuild(&mut h.tables);
    receive(&mut h, B, KB, BT, EP, LAND).unwrap();
    h
}

/// Everything a refused call must leave as it was.
fn state(h: &Held) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {}",
        h.tables.iter().map(|t| &t.slots).collect::<Vec<_>>(),
        h.ipc.th,
        h.ipc.queues,
        h.ipc.inbox,
        h.ipc.reply_to,
        h.notes.word,
        h.waits.actor,
        h.waits.note,
        h.waits.via,
        h.clock,
    )
}

fn act(h: &mut Held, a: Act) -> Result<(), Refused> {
    match a {
        Act::Send => send(h, A, KA, AT, UNDER, Msg::EMPTY, false, 0).map(drop),
        Act::Call => send(h, A, KA, AT, UNDER, Msg::EMPTY, true, 0).map(drop),
        Act::SendCarrying => send(h, A, KA, AT, UNDER, Msg::EMPTY, false, NOTE).map(drop),
        Act::Receive => receive(h, A, KA, AT, UNDER, 0).map(drop),
        Act::Signal => signal(h, A, KA, AT, UNDER, 1).map(drop),
        Act::Wait => wait(h, A, KA, AT, UNDER, true).map(drop),
    }
}

#[test]
fn each_object_call_goes_ahead_exactly_with_the_rights_it_needs() {
    let mut cases = 0;
    for (a, kind, need) in TABLE {
        for rights in 0..=all(kind) {
            if rights & !all(kind) != 0 {
                continue;
            }
            let mut h = world(kind, rights);
            let was = state(&h);
            let got = act(&mut h, a);
            if rights & need == need {
                assert!(
                    got.is_ok(),
                    "{a:?} with rights {rights:#b} (needs {need:#b}) was refused: {got:?}"
                );
            } else {
                assert_eq!(
                    got,
                    Err(Refused::Ipc(IpcError::NoRight)),
                    "{a:?} with rights {rights:#b} (needs {need:#b})"
                );
                assert_eq!(
                    state(&h),
                    was,
                    "{a:?} with rights {rights:#b}: a refused call changed something"
                );
            }
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "{a:?} with rights {rights:#b}: {bad:?}");
            cases += 1;
        }
    }
    assert_eq!(cases, 4 * 8 + 2 * 4, "every call against every set of its rights");
}

#[test]
fn a_capability_of_the_other_kind_passes_for_none_of_its_rights() {
    for (a, kind, _) in TABLE {
        let other = if kind == KIND_ENDPOINT { KIND_NOTIFICATION } else { KIND_ENDPOINT };
        let mut h = world(other, all(other));
        let was = state(&h);
        let want =
            if kind == KIND_ENDPOINT { IpcError::NotEndpoint } else { IpcError::NotNotification };
        assert_eq!(
            act(&mut h, a),
            Err(Refused::Ipc(want)),
            "{a:?} through a capability of the other kind"
        );
        assert_eq!(state(&h), was, "{a:?}: a refused call changed something");
    }
}

#[test]
fn a_carried_capability_lands_with_the_rights_it_had() {
    for rights in [NOTE_ALL, RIGHT_SIGNAL, RIGHT_WAIT, 0] {
        let mut h = world(KIND_ENDPOINT, EP_ALL);
        h.tables[A as usize].slots[NOTE as usize].as_mut().unwrap().rights = rights;
        act(&mut h, Act::SendCarrying).unwrap();
        let landed = h.tables[B as usize].slots[LAND as usize].unwrap();
        assert_eq!(landed.rights, rights, "a carried capability's rights changed on the way");
    }
}

#[test]
fn a_copy_or_mint_asks_for_no_right_its_source_lacks() {
    let mut cases = 0;
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for held in 0..=all(kind) {
            for asked in 0..=all(kind) {
                if (held | asked) & !all(kind) != 0 {
                    continue;
                }
                for mint in [false, true] {
                    let mut h = world(kind, held);
                    let call = if mint {
                        Call::Mint { src: UNDER, dst: 10, rights: asked, badge: 7 }
                    } else {
                        Call::Copy { src: UNDER, dst: 10, rights: asked }
                    };
                    let was = state(&h);
                    let got = run(&mut h, A, KA, call);
                    if asked & !held == 0 {
                        assert_eq!(got, Ok(()), "{call:?} from rights {held:#b}");
                        let k = h.tables[A as usize].slots[10].unwrap();
                        assert_eq!(
                            k.rights, asked,
                            "{call:?}: the copy holds other rights than asked"
                        );
                    } else {
                        assert_eq!(
                            got,
                            Err(Refused::Cap(CapError::RightsGrow)),
                            "{call:?} from rights {held:#b}"
                        );
                        assert_eq!(state(&h), was, "{call:?}: a refused copy changed something");
                    }
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(
        cases,
        2 * (8 * 8 + 4 * 4),
        "every pair of rights held and asked, copied and minted"
    );
}
