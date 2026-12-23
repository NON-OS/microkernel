// NONOS Operating System (AGPL-3.0-or-later)
//! The poll of the SMC keys against a model SMC: one command at a time; a
//! lost, late, refused, wrong-sized or wrongly named answer costs that key
//! alone; a round reads its part and ends whatever the SMC does; and an SMC
//! that stopped answering is no longer asked until it caught up.

use crate::apple::smc::{Smc, SmcError};
use crate::apple::smc_keys::Key;
use crate::apple::smc_lid_button::{lid_closed, power_down};
use crate::apple::smc_poll::*;
use crate::apple::smc_value::Value;
use crate::smc_model::{Fault, Model};

const MS: u64 = 1_000_000;
const KEYS: [Key; 3] = [Key::Voltage, Key::Percent, Key::Lid];
const GOOD: [Option<Value>; 3] =
    [Some(Value::U16(11_980)), Some(Value::U8(57)), Some(Value::U8(0))];

pub fn ready() -> Smc {
    let mut s = Smc::without_buffer();
    assert!(s.inbound(0x2_3fe0_4000).is_ok());
    s
}

/// One round of every key from `now`, and the time it ended.
pub fn round<const N: usize>(p: &mut Poll<N>, s: &mut Smc, m: &mut Model, mut now: u64) -> u64 {
    assert!(p.begin(0..N));
    for _ in 0..1_000 {
        match p.next(s, now).unwrap() {
            Step::Done => return now,
            Step::Send(msg) => m.send(msg),
            Step::Wait(until) => now = until,
        }
        for msg in m.to_ap.drain(..) {
            assert_eq!(p.inbound(s, msg), Ok(None));
        }
    }
    panic!("a round without end");
}

fn all(p: &Poll<3>) -> [Option<Value>; 3] {
    KEYS.map(|k| p.got(k))
}

#[test]
fn a_round_reads_its_part_and_no_more() {
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    assert_eq!((all(&p), p.got(Key::External)), ([None; 3], None));
    assert_eq!(p.next(&mut s, 0), Ok(Step::Done), "no round begun");
    round(&mut p, &mut s, &mut m, 0);
    assert_eq!((all(&p), m.log.len()), (GOOD, 3));
    m.set(b"BUIC", &[56]);
    m.set(b"MSLD", &[1]);
    assert!(p.begin(1..2));
    let Ok(Step::Send(msg)) = p.next(&mut s, 0) else { panic!("nothing sent") };
    m.send(msg);
    p.inbound(&mut s, m.to_ap.pop_front().unwrap()).unwrap();
    assert_eq!(p.next(&mut s, 0), Ok(Step::Done));
    assert_eq!(all(&p), [GOOD[0], Some(Value::U8(56)), GOOD[2]]);
}

#[test]
fn one_command_out_and_one_round_at_a_time() {
    let (mut s, mut p) = (ready(), Poll::new(KEYS));
    assert!(p.begin(0..3));
    assert!(!p.begin(0..3));
    assert!(matches!(p.next(&mut s, 0), Ok(Step::Send(_))));
    assert_eq!(p.next(&mut s, 1), Ok(Step::Wait(500 * MS)));
    assert_eq!(p.next(&mut s, 500 * MS - 1), Ok(Step::Wait(500 * MS)));
    assert!(matches!(p.next(&mut s, 500 * MS), Ok(Step::Send(_))), "the deadline moves on");
    let (mut busy, mut q) = (ready(), Poll::new(KEYS));
    busy.read_key(1, 1).unwrap();
    q.begin(0..3);
    assert_eq!(q.next(&mut busy, 0), Err(SmcError::Busy), "the command of another");
    busy.timed_out();
    assert!(matches!(q.next(&mut busy, 0), Ok(Step::Send(_))), "the round waited");
}

#[test]
fn a_bad_answer_costs_its_key_alone_until_it_is_read_again() {
    for f in [Fault::Lose, Fault::Late, Fault::WrongId, Fault::WrongSize, Fault::Refuse] {
        for (n, name) in [b"B0AV", b"BUIC", b"MSLD"].into_iter().enumerate() {
            let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
            round(&mut p, &mut s, &mut m, 0);
            m.fault(name, f);
            round(&mut p, &mut s, &mut m, 0);
            let mut want = GOOD;
            want[n] = None;
            assert_eq!(all(&p), want, "{name:?}");
            round(&mut p, &mut s, &mut m, 0);
            assert_eq!(all(&p), GOOD);
        }
    }
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    m.keys.remove(b"BUIC");
    m.set(b"MSLD", &[0; 2]);
    round(&mut p, &mut s, &mut m, 0);
    assert_eq!(all(&p), [GOOD[0], None, None], "not there, and of another size");
}

#[test]
fn a_late_answer_is_not_taken_for_the_next_key() {
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    m.fault(b"B0AV", Fault::Late);
    p.begin(0..3);
    let Ok(Step::Send(first)) = p.next(&mut s, 0) else { panic!("nothing sent") };
    m.send(first);
    let Ok(Step::Send(second)) = p.next(&mut s, 500 * MS) else { panic!("nothing sent") };
    m.send(second);
    assert_eq!(p.inbound(&mut s, m.held[0]), Ok(None));
    assert_eq!(all(&p), [None; 3]);
    p.inbound(&mut s, m.to_ap[0]).unwrap();
    assert_eq!(all(&p), [None, GOOD[1], None]);
}

#[test]
fn a_notification_is_handed_back_and_the_answer_still_counts() {
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    p.begin(0..1);
    let Ok(Step::Send(msg)) = p.next(&mut s, 0) else { panic!("nothing sent") };
    m.send(msg);
    assert_eq!(p.inbound(&mut s, 0x7203_0100 << 32 | 0x18), Ok(Some(0x7203_0100)));
    p.inbound(&mut s, m.to_ap[0]).unwrap();
    assert_eq!(p.got(Key::Voltage), GOOD[0]);
}

#[test]
fn an_answer_in_between_is_not_silence() {
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    for n in 0..20 {
        m.fault(b"BUIC", Fault::Lose);
        round(&mut p, &mut s, &mut m, n * 10_000 * MS);
        assert_eq!(all(&p), [GOOD[0], None, GOOD[2]], "round {n}");
    }
}

#[test]
fn a_silent_smc_is_asked_no_more_until_it_caught_up() {
    let (mut s, mut m, mut p) = (ready(), Model::laptop(), Poll::new(KEYS));
    round(&mut p, &mut s, &mut m, 0);
    m.dead = true;
    m.log.clear();
    let mut now = 0;
    for _ in 0..10 {
        now = round(&mut p, &mut s, &mut m, now);
    }
    assert_eq!((now, m.log.len()), (8 * 500 * MS, 8), "well under the 16 ids");
    assert_eq!(all(&p), [None; 3]);
    m.dead = false;
    // Its commands had the ids 4 to 11.
    p.inbound(&mut s, 10 << 12).unwrap();
    round(&mut p, &mut s, &mut m, now);
    assert_eq!(m.log.len(), 8, "an older answer: more may come");
    p.inbound(&mut s, 11 << 12).unwrap();
    round(&mut p, &mut s, &mut m, now);
    assert_eq!(all(&p), GOOD, "the last one");
}

#[test]
fn the_lid_and_the_button_are_read_as_linux_reads_them() {
    assert_eq!([0, 1, 2].map(|v| lid_closed(Some(Value::U8(v)))), [false, true, true].map(Some));
    assert_eq!([2, 3].map(|v| power_down(Some(Value::U32(v)))), [Some(false), Some(true)]);
    assert_eq!((lid_closed(None), power_down(None)), (None, None));
}
