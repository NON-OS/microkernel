// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor brought up through the IOMMU contract of the kernel, its own
//! DART set and its own frames (coproc_memory_kernel.rs): whichever
//! allocation fails, and when the coprocessor crashes, its stream is off and
//! every frame is back; while a flush sticks nothing it could reach is.

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::coproc_memory_kernel::{DomainSpace, RunFrames};
use crate::apple::mtp_bring_up::{BringUp, BringUpError, Failed};
use crate::apple::rtkit_session::{Buffers, SessionError};
use crate::asc_mailbox_tests::Model;
use crate::dma_bench::*;
use crate::memory::iommu::{DeviceAddress, IommuDomain, IommuError};

type Memory = CoprocMemory<DomainSpace, RunFrames>;
/// A run of more than one page.
const RUN: u64 = 0x1_2000;

fn attached() -> Result<Memory, IommuError> {
    let domain = IommuDomain::allocate()?;
    domain.attach_device(DeviceAddress::dart(DART.0, DART.1))?;
    Ok(CoprocMemory::new(DomainSpace(domain), RunFrames, (0, 1 << 36)).unwrap())
}

/// HELLO, a map with the crash log and the syslog, IOP power ON, a buffer for
/// each of the two, and the crash log asking for one more: a crash.
fn crash_after_two_buffers() -> Model {
    let model = Model::new(16);
    let (map, asked) = (1 << 51 | 0b110, 1 << 52 | 0x12 << 44);
    let words = [(1 << 52 | 12 << 16 | 11, 0), (8 << 52 | map, 0), (7 << 52 | 0x20, 0)];
    model.to_ap.borrow_mut().extend(words);
    model.to_ap.borrow_mut().extend([(asked, 2), (asked, 1), (asked, 1)]);
    model
}

/// Woken and stepped once: how it failed.
fn bring_up(memory: &mut Memory) -> Failed {
    let model = crash_after_two_buffers();
    BringUp::wake(&model, 0).step(memory, 0).err().expect("it crashes")
}

#[test]
fn whichever_allocation_fails_the_stream_is_off_and_every_frame_is_back() {
    alone(|| {
        for left in 0.. {
            fail_allocations_after(left);
            let why = attached().map(|mut memory| bring_up(&mut memory).why);
            assert_eq!((frames_out(), stream_on()), (0, false), "{left} allocations");
            match why {
                // The root, the one table under it, and the two runs.
                Ok(BringUpError::Session(SessionError::Crashed)) => return assert_eq!(left, 4),
                Ok(why) => assert!(matches!(why, BringUpError::Session(SessionError::NoBuffer(_)))),
                Err(why) => assert_eq!((left, why), (0, IommuError::PageTableExhausted)),
            }
        }
    });
}

#[test]
fn a_flush_that_sticks_at_the_end_keeps_every_frame_the_device_could_reach() {
    alone(|| {
        let mut memory = attached().unwrap();
        // One page: after the first try the tables hold nothing of it.
        assert!(memory.give(2, 0x1000, None).is_some());
        let held = frames_out();
        regs().busy_reads.set(u32::MAX);
        assert_eq!((memory.stop(), memory.stop()), (1, 1), "nor does asking twice free it");
        assert_eq!(frames_out(), held);
        drop(memory);
        assert_eq!((frames_out(), stream_on()), (held, false), "its tables stay too");
    });
}

#[test]
fn a_run_left_stranded_is_freed_once_its_stream_was_flushed() {
    alone(|| {
        let mut memory = attached().unwrap();
        // Mapped behind the back of `memory`, so its next run fails partway.
        let taken = memory.give(1, 0x4000, Some(0xc000)).unwrap();
        let mut beside = CoprocMemory::new(memory.space, RunFrames, (0, 1 << 36)).unwrap();
        assert_eq!(taken, 0xc000);
        let held = frames_out();
        regs().busy_reads.set(u32::MAX);
        assert_eq!(beside.give(2, RUN, None), None);
        assert_eq!((beside.stranded, beside.stop()), (1, 1), "not flushed, so not freed");
        assert!(frames_out() > held);
        regs().busy_reads.set(1);
        assert_eq!(beside.stop(), 0);
        assert_eq!(frames_out(), held);
    });
}
