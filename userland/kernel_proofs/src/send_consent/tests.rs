// NONOS Operating System (AGPL-3.0-or-later)
//! Every sequence of up to six operations over two digests and two codes,
//! against a model written from the words of the rule: an approval exists only
//! after a redeem that matched the ask digest and code, it is taken once
//! and only for its digest, and an ask or a redeem closes what came before.

use super::rule::{Consent, Digest};

const D: [Digest; 2] = [[1; 32], [2; 32]];
const C: [u32; 2] = [123_456, 654_321];

#[derive(Clone, Copy, Debug)]
enum Op {
    Arm(usize, usize),
    Redeem(usize, usize),
    Take(usize),
}

fn ops() -> Vec<Op> {
    let mut v = Vec::new();
    for d in 0..2 {
        v.push(Op::Take(d));
        for c in 0..2 {
            v.push(Op::Arm(d, c));
            v.push(Op::Redeem(d, c));
        }
    }
    v
}

/// The model: what is asked, what is approved, and each answer.
#[derive(Default, Clone, Copy)]
struct Model {
    asked: Option<(usize, usize)>,
    approved: Option<usize>,
}

impl Model {
    fn step(&mut self, op: Op) -> Option<bool> {
        match op {
            Op::Arm(d, c) => {
                *self = Model { asked: Some((d, c)), approved: None };
                None
            }
            Op::Redeem(d, c) => {
                let ok = self.asked == Some((d, c));
                self.asked = None;
                if ok {
                    self.approved = Some(d);
                }
                Some(ok)
            }
            Op::Take(d) => {
                let ok = self.approved == Some(d);
                if ok {
                    self.approved = None;
                }
                Some(ok)
            }
        }
    }
}

fn run(seq: &[Op]) {
    let (mut real, mut model) = (Consent::new(), Model::default());
    for (i, &op) in seq.iter().enumerate() {
        let got = match op {
            Op::Arm(d, c) => {
                real.arm(D[d], C[c]);
                None
            }
            Op::Redeem(d, c) => Some(real.redeem(D[d], C[c])),
            Op::Take(d) => Some(real.take(D[d])),
        };
        assert_eq!(got, model.step(op), "{seq:?} at {i}");
    }
}

#[test]
fn every_sequence_of_up_to_six_operations() {
    let all = ops();
    let mut seq = Vec::new();
    fn go(all: &[Op], seq: &mut Vec<Op>, left: usize) {
        run(seq);
        if left == 0 {
            return;
        }
        for &op in all {
            seq.push(op);
            go(all, seq, left - 1);
            seq.pop();
        }
    }
    go(&all, &mut seq, 6);
}

#[test]
fn no_approval_without_the_code() {
    let mut c = Consent::new();
    assert!(!c.take(D[0]), "nothing approved before an ask");
    c.arm(D[0], C[0]);
    assert!(!c.take(D[0]), "an ask is not an approval");
    assert!(!c.redeem(D[0], C[1]), "a wrong code");
    assert!(!c.redeem(D[0], C[0]), "one guess an ask");
    assert!(!c.take(D[0]));
}
