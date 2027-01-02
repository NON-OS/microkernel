// NONOS Operating System (AGPL-3.0-or-later)
//! What comes late at MTP: an answer that was there in time is taken, and a
//! fault of a keyboard that is up is told whatever its DART held before.

use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dchid_start::{Phase, Start};
use crate::apple::dockchannel::*;
use crate::apple::mtp_kept::Kept;
use crate::apple::mtp_state::{Off, Reached};
use crate::arch::aarch64::iommu::dart::regs::ERROR;
use crate::arch::aarch64::iommu::dart::unit::Dart;
use crate::dart_unit_model::{Regs, P3_36};
use crate::mtp_model::{init, Mtp, KEYBOARD};

/// The codes logged, for a code the DART records before each step.
fn logged(steps: &[(u32, Reached)]) -> Vec<u16> {
    let regs = Regs::new(P3_36, 4);
    let dart = Dart::reset(&regs).unwrap();
    let (mut k, mut log) = (Kept::EMPTY, Vec::new());
    for &(code, reached) in steps {
        if code != 0 {
            regs.set(ERROR, 0x8000_0000 | code);
        }
        k.reached(reached);
        if k.wants_fault() {
            let f = dart.fault();
            if k.looked(f.map(|_| Off::NotGiven)) {
                log.push(f.unwrap().code);
            }
        }
    }
    log
}

#[test]
fn a_fault_after_the_keyboard_is_up_is_told() {
    use Reached::{Enabled, Hello, Started};
    assert_eq!(logged(&[(1, Started), (2, Hello), (0, Enabled), (8, Enabled)]), [1, 8]);
    assert_eq!(logged(&[(1, Started), (0, Enabled), (8, Enabled), (4, Enabled)]), [1, 8]);
    assert_eq!(logged(&[(0, Started), (2, Enabled), (8, Enabled), (4, Enabled)]), [2, 8]);
    assert_eq!(logged(&[(0, Started), (0, Enabled), (8, Enabled), (4, Enabled)]), [8]);
}

#[test]
fn an_answer_in_time_read_late_is_taken() {
    let ready: &[u8] = &[0xf1, 9, 0, 0];
    for before in [&[][..], &[ready; 3]] {
        for (late, left) in [(1, 0), (9, 0), (1, 6), (9, 20)] {
            let mut m = Mtp::default();
            m.event(&init(KEYBOARD, "keyboard", None));
            m.answer_late(before, late * COMMAND_NS, left);
            let phase = m.start.ifaces[usize::from(KEYBOARD)].unwrap().phase;
            assert_eq!(phase, Phase::Enabled, "{late} s, behind {}, {left} left", before.len());
        }
    }
}

/// Headers out of form without an end, and room for any command.
struct Talker;

impl ChannelRegs for Talker {
    fn read32(&self, _: ChanReg) -> u32 {
        u32::MAX
    }
    fn write32(&self, _: ChanReg, _: u32) {}
    fn write8(&self, _: ChanReg, _: u8) {}
}

#[test]
fn an_mtp_that_never_stops_talking_ends_a_command_all_the_same() {
    let ch = Channel::new(Talker, 0x800).unwrap();
    let (mut pump, mut s) = (Pump::default(), Start::default());
    let mut step = |s: &mut Start, now| pump.step(&ch, s, now, |_, _, _| {}, |_| {}).unwrap();
    for from in [0, 9 * COMMAND_NS] {
        s.send(3, 0x81, &[0xd9]).unwrap();
        step(&mut s, from);
        step(&mut s, from + COMMAND_NS + 5);
        step(&mut s, from + 2 * COMMAND_NS + 4);
        assert_eq!(s.answered(), None, "its answer may still be behind the rest");
        step(&mut s, from + 2 * COMMAND_NS + 5);
        assert!(s.answered().is_some_and(|a| !a.ok));
    }
}
