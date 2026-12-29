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

//! Settings' first page reads every stored value from the policy store
//! (ipc/hydrate.rs), each read the real call, budget and decode
//! (ipc/call.rs, exchange.rs, op_get.rs) over the stand-in libc. Every
//! answer the store could give is tried on every field, then mixed at
//! random over whole passes: whatever comes back, the pass makes one call
//! per field at most, waits out at most one reply budget, stores only a
//! value of the kind the field holds, and gives no call a wait of 0. An
//! answer of no bytes reads as none; a longer one of the right kind is read
//! from its first bytes, a string cut to what the panel holds.

use std::cell::RefCell;
use std::rc::Rc;

use nonos_libc::answer_calls;
use nonos_policy_proto::{
    kind_of, Field, Header, E_INVAL, E_NOT_READY, HDR_LEN, IPC_PAYLOAD_MAX, KIND_BOOL, KIND_I8,
    KIND_STR, KIND_U64, KIND_U8, OP_GET, STR_MAX,
};

use crate::ipc::error::IpcError;
use crate::ipc::hydrate_pass::hydrate_fields;
use crate::ipc::op_get::op_get;
use crate::ipc::timeout::REPLY_TIMEOUT_MS;
use crate::settings::schema::ALL_FIELDS;
use crate::settings::state::cache::{FieldValue, STRING_CAP};

const PORT: u32 = 9;

/// Every kind of answer the store, or the kernel between, can give a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Silent,
    Empty,
    ShortHeader,
    OtherOp,
    OtherField,
    OtherKind,
    NotReady,
    Refused,
    BodyCut,
    Value,
    LongString,
    Noise,
}

const ANSWERS: [Answer; 12] = [
    Answer::Silent,
    Answer::Empty,
    Answer::ShortHeader,
    Answer::OtherOp,
    Answer::OtherField,
    Answer::OtherKind,
    Answer::NotReady,
    Answer::Refused,
    Answer::BodyCut,
    Answer::Value,
    Answer::LongString,
    Answer::Noise,
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn byte(&mut self) -> u8 {
        self.next() as u8
    }
}

/// What the stand-in store saw of one pass.
#[derive(Default)]
struct Seen {
    calls: usize,
    silent: usize,
    budgets: Vec<u64>,
    /// The value each field was answered with, when it was one.
    sent: Vec<(u32, Vec<u8>)>,
}

fn frame(op: u16, field: u32, kind: u8, status: u16, body: &[u8], len: u16) -> Vec<u8> {
    let mut out = vec![0u8; HDR_LEN];
    Header { op, field, kind, status, payload_len: len }.encode(&mut out);
    out.extend_from_slice(body);
    out
}

fn value_body(kind: u8, rng: &mut Rng) -> Vec<u8> {
    let n = match kind {
        KIND_BOOL | KIND_U8 | KIND_I8 => 1,
        KIND_U64 => 8,
        _ => (rng.next() % (STR_MAX as u64 + 1)) as usize,
    };
    (0..n).map(|_| rng.byte()).collect()
}

/// The answer `a` to the read in `req`, None for no answer in time.
fn answer(a: Answer, req: &[u8], rng: &mut Rng, seen: &mut Seen) -> Option<Vec<u8>> {
    let h = Header::decode(&req[..HDR_LEN]).expect("a read the store can decode");
    assert_eq!((h.op, h.payload_len), (OP_GET, 0), "a read, with no body");
    let kind = kind_of(nonos_policy_proto::decode_field(h.field).expect("a field"));
    let (f, k) = (h.field, kind);
    Some(match a {
        Answer::Silent => {
            seen.silent += 1;
            return None;
        }
        // No bytes at all reads as no answer (exchange.rs): it ends the pass.
        Answer::Empty => {
            seen.silent += 1;
            Vec::new()
        }
        Answer::ShortHeader => {
            frame(OP_GET, f, k, 0, &[], 0)[..(1 + rng.next() as usize % (HDR_LEN - 1))].to_vec()
        }
        Answer::OtherOp => frame(OP_GET + 1, f, k, 0, &[1; 8], 8),
        Answer::OtherField => frame(OP_GET, f ^ 1, k, 0, &[1; 8], 8),
        Answer::OtherKind => frame(OP_GET, f, k % 6 + 1, 0, &[1; 8], 8),
        Answer::NotReady => frame(OP_GET, f, k, E_NOT_READY, &[], 0),
        Answer::Refused => frame(OP_GET, f, k, E_INVAL, &[], 0),
        Answer::BodyCut => frame(OP_GET, f, k, 0, &[7; 2], 64),
        Answer::Value => {
            let body = value_body(k, rng);
            seen.sent.push((f, body.clone()));
            frame(OP_GET, f, k, 0, &body, body.len() as u16)
        }
        Answer::LongString => {
            let body: Vec<u8> = (0..IPC_PAYLOAD_MAX - HDR_LEN).map(|_| rng.byte()).collect();
            let len = body.len() as u16;
            seen.sent.push((f, body.clone()));
            frame(OP_GET, f, k, 0, &body, len)
        }
        Answer::Noise => {
            let n = 1 + rng.next() as usize % (IPC_PAYLOAD_MAX + 32);
            (0..n).map(|_| rng.byte()).collect()
        }
    })
}

/// The kind a value read in holds.
fn kind_held(v: &FieldValue) -> u8 {
    match v {
        FieldValue::Bool(_) => KIND_BOOL,
        FieldValue::U8(_) => KIND_U8,
        FieldValue::I8(_) => KIND_I8,
        FieldValue::U64(_) => KIND_U64,
        FieldValue::Str { len, .. } => {
            assert!(*len <= STRING_CAP);
            KIND_STR
        }
        FieldValue::Unknown => 0,
    }
}

/// One pass over every field, each read answered by `pick`: what it stored,
/// its report, and what the store saw.
fn pass(
    mut pick: impl FnMut(Field, &mut Rng) -> Answer + 'static,
    seed: u64,
) -> (Vec<(Field, FieldValue)>, Option<IpcError>, Seen) {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let rng = Rc::new(RefCell::new(Rng(seed | 1)));
    let (s, r) = (seen.clone(), rng.clone());
    answer_calls(move |port, req, budget| {
        assert_eq!(port, u64::from(PORT));
        let mut s = s.borrow_mut();
        let mut r = r.borrow_mut();
        s.calls += 1;
        s.budgets.push(budget);
        let h = Header::decode(&req[..HDR_LEN])?;
        let field = nonos_policy_proto::decode_field(h.field)?;
        let a = pick(field, &mut r);
        answer(a, req, &mut r, &mut s)
    });
    let mut stored = Vec::new();
    let err = hydrate_fields(ALL_FIELDS, |f| op_get(PORT, f), |f, v| stored.push((f, v)));
    let seen = std::mem::take(&mut *seen.borrow_mut());
    (stored, err, seen)
}

/// What holds of every pass, whatever the store answered.
fn bounded(stored: &[(Field, FieldValue)], err: Option<IpcError>, seen: &Seen) {
    assert!(seen.calls <= ALL_FIELDS.len(), "{} calls for {} fields", seen.calls, ALL_FIELDS.len());
    assert!(seen.silent <= 1, "a silent store ends the pass");
    assert!(seen.budgets.iter().all(|&b| b == REPLY_TIMEOUT_MS && b > 0), "{:?}", seen.budgets);
    let waited = seen.silent as u64 * REPLY_TIMEOUT_MS + seen.calls as u64;
    assert!(waited <= REPLY_TIMEOUT_MS + ALL_FIELDS.len() as u64, "waited {waited} ms");
    if seen.silent == 1 && seen.calls == seen.budgets.len() {
        assert!(err == Some(IpcError::RecvTimeout));
    }
    for (f, v) in stored {
        assert_eq!(kind_held(v), kind_of(*f), "field {} stored a value of another kind", *f as u32);
        let (_, body) =
            seen.sent.iter().find(|(id, _)| *id == *f as u32).expect("answered with a value");
        let want = &body[..body.len().min(STRING_CAP)];
        match v {
            FieldValue::Str { bytes, len } => assert_eq!(&bytes[..*len], want),
            FieldValue::Bool(b) => assert_eq!(*b, body[0] != 0),
            FieldValue::U8(x) => assert_eq!(*x, body[0]),
            FieldValue::I8(x) => assert_eq!(*x, body[0] as i8),
            FieldValue::U64(x) => assert_eq!(x.to_le_bytes().as_slice(), &body[..8]),
            FieldValue::Unknown => unreachable!(),
        }
    }
}

#[test]
fn every_answer_on_every_field_is_bounded_and_stores_only_its_own_kind() {
    for &a in &ANSWERS {
        let (stored, err, seen) = pass(move |_, _| a, 7);
        bounded(&stored, err, &seen);
        let all = ALL_FIELDS.len();
        let want_calls = if matches!(a, Answer::Silent | Answer::Empty) { 1 } else { all };
        assert_eq!(seen.calls, want_calls, "{a:?}");
        let valued = matches!(a, Answer::Value) || (a == Answer::LongString);
        assert_eq!(!stored.is_empty(), valued, "{a:?}: stored {}", stored.len());
    }
}

#[test]
fn passes_of_mixed_answers_stay_inside_their_bound() {
    for seed in 1..=3_000u64 {
        let (stored, err, seen) =
            pass(|_, r| ANSWERS[(r.next() % ANSWERS.len() as u64) as usize], seed);
        bounded(&stored, err, &seen);
    }
}

#[test]
fn one_silent_field_anywhere_ends_the_pass_there() {
    for (at, &target) in ALL_FIELDS.iter().enumerate() {
        let (stored, err, seen) = pass(
            move |f, _| if f as u32 == target as u32 { Answer::Silent } else { Answer::Value },
            3,
        );
        bounded(&stored, err, &seen);
        assert_eq!(seen.calls, at + 1);
        assert_eq!(stored.len(), at);
    }
}
