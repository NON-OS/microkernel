// NONOS Operating System (AGPL-3.0-or-later)
//! Every sequence of up to five operations over two digests, two codes and
//! two processes, against a model written from the words of the rule: an
//! approval exists only after a redeem by the asking process that matched
//! the ask digest and code, it is taken once and only for its digest sent
//! by that process, an ask closes what came before, and a redeem by another
//! process changes nothing.

use super::rule::{Consent, Digest, Pid};

const D: [Digest; 2] = [[1; 32], [2; 32]];
const C: [u32; 2] = [123_456, 654_321];
const P: [Pid; 2] = [7, 9];

#[derive(Clone, Copy, Debug)]
enum Op {
    Arm(usize, usize, usize),
    Redeem(usize, usize, usize),
    Take(usize, usize),
}

fn ops() -> Vec<Op> {
    let mut v = Vec::new();
    for d in 0..2 {
        for p in 0..2 {
            v.push(Op::Take(d, p));
            for c in 0..2 {
                v.push(Op::Arm(d, c, p));
                v.push(Op::Redeem(d, c, p));
            }
        }
    }
    v
}

/// The model: what is asked by whom, what is approved for whom.
#[derive(Default)]
struct Model {
    asked: Option<(usize, usize, usize)>,
    approved: Option<(usize, usize)>,
}

impl Model {
    fn step(&mut self, op: Op) -> Option<bool> {
        match op {
            Op::Arm(d, c, p) => {
                *self = Model { asked: Some((d, c, p)), approved: None };
                None
            }
            Op::Redeem(d, c, p) => {
                match self.asked {
                    Some((_, _, ap)) if ap == p => {}
                    _ => return Some(false),
                }
                let (ad, ac, _) = self.asked.take()?;
                let ok = (ad, ac) == (d, c);
                if ok {
                    self.approved = Some((d, p));
                }
                Some(ok)
            }
            Op::Take(d, p) => {
                let ok = self.approved == Some((d, p));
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
            Op::Arm(d, c, p) => {
                real.arm(D[d], C[c], P[p]);
                None
            }
            Op::Redeem(d, c, p) => Some(real.redeem(D[d], C[c], P[p])),
            Op::Take(d, p) => Some(real.take(D[d], P[p])),
        };
        assert_eq!(got, model.step(op), "{seq:?} at {i}");
    }
}

#[test]
fn every_sequence_of_up_to_five_operations() {
    let all = ops();
    let mut seq = Vec::new();
    fn go(all: &[Op], seq: &mut Vec<Op>, left: usize) {
        run(seq);
        for &op in all.iter().take(if left == 0 { 0 } else { all.len() }) {
            seq.push(op);
            go(all, seq, left - 1);
            seq.pop();
        }
    }
    go(&all, &mut seq, 5);
}

#[test]
fn no_approval_without_the_code() {
    let mut c = Consent::new();
    assert!(!c.take(D[0], P[0]), "nothing approved before an ask");
    c.arm(D[0], C[0], P[0]);
    assert!(!c.take(D[0], P[0]), "an ask is not an approval");
    assert!(!c.redeem(D[0], C[1], P[0]), "a wrong code");
    assert!(!c.redeem(D[0], C[0], P[0]), "one guess an ask");
    assert!(!c.take(D[0], P[0]));
}

#[test]
fn the_approval_is_the_asking_processs_alone() {
    let mut c = Consent::new();
    c.arm(D[0], C[0], P[0]);
    assert!(!c.redeem(D[0], C[0], P[1]), "another process redeems");
    assert!(c.is_open_for(P[0]), "and the ask stays open for the asker");
    assert!(c.redeem(D[0], C[0], P[0]));
    assert!(!c.take(D[0], P[1]), "taken for another sender");
    assert!(c.take(D[0], P[0]), "the approval was left for its sender");
    assert!(!c.take(D[0], P[0]), "once");
}
