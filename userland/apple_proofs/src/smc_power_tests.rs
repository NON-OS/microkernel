// NONOS Operating System (AGPL-3.0-or-later)
//! Power off and restart through the SMC: MBSE is written twice, the notice
//! and then the act, with the values laid out as Linux writes them; a
//! missed notice still leads to the act; a refused or silent act, or an SMC
//! not ready, is the failure; a stray is never taken as the answer.

use crate::apple::smc::*;
use crate::apple::smc_power::*;

const SRAM: (u64, u64) = (0x2_3fe0_0000, 0x10_0000);

fn ready() -> Smc {
    let mut s = Smc::new(SRAM);
    assert!(s.inbound(SRAM.0).is_ok());
    s
}

#[test]
fn values_are_laid_out_as_linux_writes_them() {
    assert_eq!(MBSE, 0x4d42_5345);
    assert_eq!(shmem_value(b"off1"), *b"1ffo");
    assert_eq!(shmem_value(b"phra"), *b"arhp");
    assert_eq!((Power::Off.notice(), Power::Off.act()), (b"offw", b"off1"));
    assert_eq!((Power::Restart.notice(), Power::Restart.act()), (b"rest", b"phra"));
}

#[test]
fn power_off_writes_the_notice_then_the_act() {
    let mut s = ready();
    let mut q = Sequence::new(Power::Off);
    let w = q.next(&mut s).unwrap();
    assert_eq!(w.shmem, *b"wffo");
    assert_eq!((w.msg as u8, (w.msg >> 16) as u8, (w.msg >> 32) as u32), (MSG_WRITE_KEY, 4, MBSE));
    assert_eq!(q.next(&mut s), None, "one write out at a time");
    let r = s.inbound(w.msg & 0xf000);
    q.answered(r);
    let w = q.next(&mut s).unwrap();
    assert_eq!(w.shmem, *b"1ffo");
    q.answered(s.inbound(w.msg & 0xf000));
    assert_eq!((q.stage(), q.notice_missed), (Stage::Taken, false));
    assert_eq!(q.next(&mut s), None);
}

#[test]
fn a_refused_notice_still_leads_to_the_act() {
    let mut s = ready();
    let mut q = Sequence::new(Power::Restart);
    let w = q.next(&mut s).unwrap();
    q.answered(s.inbound((w.msg & 0xf000) | 0x84));
    assert_eq!((q.stage(), q.notice_missed), (Stage::Act, true));
    let w = q.next(&mut s).unwrap();
    assert_eq!(w.shmem, *b"arhp");
}

#[test]
fn a_refused_or_silent_act_is_the_failure() {
    let mut s = ready();
    let mut q = Sequence::new(Power::Off);
    q.timed_out(&mut s);
    assert_eq!(q.stage(), Stage::Notice, "nothing out, nothing timed out");
    q.next(&mut s).unwrap();
    q.timed_out(&mut s);
    assert_eq!((q.stage(), q.notice_missed), (Stage::Act, true));
    let w = q.next(&mut s).unwrap();
    q.answered(Ok(Inbound::Stray));
    q.answered(Ok(Inbound::Notification(7)));
    assert_eq!(q.stage(), Stage::ActOut, "a stray is not the answer");
    q.answered(s.inbound((w.msg & 0xf000) | 0x85));
    assert_eq!(q.stage(), Stage::Failed(SmcError::Refused(0x85)));

    let (mut s, mut q) = (ready(), Sequence::new(Power::Off));
    let w = q.next(&mut s).unwrap();
    q.answered(s.inbound(w.msg & 0xf000));
    q.next(&mut s).unwrap();
    q.timed_out(&mut s);
    assert_eq!(q.stage(), Stage::Failed(SmcError::TimedOut));
}

#[test]
fn an_smc_not_ready_fails_without_sending() {
    let mut s = Smc::new(SRAM);
    let mut q = Sequence::new(Power::Off);
    assert_eq!(q.next(&mut s), None);
    assert_eq!(q.next(&mut s), None);
    assert_eq!(q.stage(), Stage::Failed(SmcError::NotReady));
}

#[test]
fn an_answer_with_no_write_out_changes_nothing() {
    for r in [Ok(Inbound::Answer { size: 0, data: 0 }), Err(SmcError::Refused(0x84))] {
        let mut s = ready();
        let mut q = Sequence::new(Power::Off);
        let before = q.stage();
        q.answered(r);
        assert_eq!((q.stage(), q.notice_missed), (before, false), "{r:?}");
        assert_eq!(q.next(&mut s).unwrap().shmem, *b"wffo", "the notice still goes first");
    }
}
