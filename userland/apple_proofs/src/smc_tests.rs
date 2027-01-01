// NONOS Operating System (AGPL-3.0-or-later)
//! The protocol of the SMC: messages laid out as Linux lays them; nothing is
//! sent before the SMC names its shared buffer, and a buffer not wholly in
//! its SRAM window is refused; one command at a time, closed only by an
//! answer of its id; a non-zero result is a refusal; notifications are
//! told apart from answers.

use crate::apple::smc::*;

const SRAM: (u64, u64) = (0x2_3fe0_0000, 0x10_0000);

fn ready() -> Smc {
    let mut s = Smc::new(SRAM);
    assert_eq!(s.inbound(SRAM.0 + 0x4000), Ok(Inbound::Ready { shmem_offset: 0x4000 }));
    s
}

#[test]
fn messages_are_laid_out_as_linux_lays_them() {
    assert_eq!(key(b"#KEY"), 0x234b_4559);
    assert_eq!(encode(MSG_READ_KEY, 3, 4, 0, key(b"B0FC")), 0x4230_4643_0004_3010);
    assert_eq!(Smc::initialize(), 0x17);
}

#[test]
fn the_shared_buffer_must_lie_in_sram() {
    for bad in [0, SRAM.0 - 1, SRAM.0 + SRAM.1 - 0xfff, u64::MAX - 10] {
        assert_eq!(Smc::new(SRAM).inbound(bad), Err(SmcError::Shmem(bad)), "{bad:#x}");
    }
    let mut s = Smc::new(SRAM);
    assert_eq!(s.read_key(key(b"#KEY"), 4), Err(SmcError::NotReady));
    assert!(s.inbound(SRAM.0 + SRAM.1 - SHMEM_SIZE).is_ok(), "the last whole buffer");
}

#[test]
fn one_command_at_a_time_closed_only_by_its_own_answer() {
    let mut s = ready();
    let m = s.read_key(key(b"#KEY"), 4).unwrap();
    let id = (m >> 12) & 0xf;
    assert_eq!(s.read_key(key(b"#KEY"), 4), Err(SmcError::Busy));
    let other = ((id + 1) & 0xf) << 12;
    assert_eq!(s.inbound(other | (4 << 16)), Ok(Inbound::Stray), "another id");
    assert_eq!(s.inbound(u64::from(MSG_NOTIFICATION) | (7 << 32)), Ok(Inbound::Notification(7)));
    assert_eq!(
        s.inbound((id << 12) | (4 << 16) | (0x1234 << 32)),
        Ok(Inbound::Answer { size: 4, data: 0x1234 })
    );
    let m = s.write_key(key(b"MBSE"), 4).unwrap();
    let id = (m >> 12) & 0xf;
    assert_eq!(s.inbound((id << 12) | 0x84), Err(SmcError::Refused(0x84)));
    assert_eq!(s.inbound((id << 12) | (4 << 16)), Ok(Inbound::Stray), "nothing waits now");
    s.read_key(key(b"#KEY"), 4).unwrap();
    s.timed_out();
    assert!(s.read_key(key(b"#KEY"), 4).is_ok(), "a timeout frees the next");
    assert_eq!(ready().read_key(1, 256), Err(SmcError::Size));
    assert_eq!(ready().write_key(1, 0), Err(SmcError::Size));
}

#[test]
fn a_size_is_taken_to_its_bound_and_never_nothing() {
    assert!(ready().read_key(1, 255).is_ok() && ready().write_key(1, 255).is_ok());
    assert!(ready().command(MSG_READ_KEY, 1, 255, 1).is_ok());
    assert_eq!(ready().command(MSG_READ_KEY, 1, 256, 1), Err(SmcError::Size));
    assert_eq!(ready().read_key(1, 0), Err(SmcError::Size));
}
