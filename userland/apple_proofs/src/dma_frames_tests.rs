// NONOS Operating System (AGPL-3.0-or-later)
//! The runs of `RunFrames` (coproc_memory_kernel.rs): wherever the allocator
//! puts its frames, a run is aligned and only its own frames stay out, and one
//! the kernel could not scrub on its return is not handed out.

use crate::apple::coproc_memory::{DmaFrames, RUN};
use crate::apple::coproc_memory_kernel::RunFrames;
use crate::dma_bench::*;

const FRAME: u64 = 4096;

#[test]
fn a_run_keeps_its_own_frames_alone_wherever_it_starts() {
    for before in 0..8 {
        for len in [RUN, 3 * RUN] {
            alone(|| {
                if before > 0 {
                    alloc_contiguous(before, AllocFlags::ZERO).unwrap();
                }
                let at = RunFrames.take(len).unwrap();
                assert!(at.is_multiple_of(RUN), "{at:#x} with {before} frames before it");
                assert_eq!(frames_out(), before + (len / FRAME) as usize, "{before} before");
                RunFrames.give_back(at, len);
                assert_eq!(frames_out(), before);
            });
        }
    }
}

#[test]
fn a_run_the_kernel_cannot_scrub_is_not_handed_out() {
    alone(|| {
        let first = RunFrames.take(RUN).unwrap();
        hide_ram_from(first + RUN);
        assert_eq!(RunFrames.take(RUN), None);
        assert_eq!(frames_out(), (RUN / FRAME) as usize, "only the first run is out");
    });
}

#[test]
fn a_run_comes_back_zeroed() {
    alone(|| {
        let at = RunFrames.take(RUN).unwrap();
        RunFrames.write(at, &[0xA5; 5000]);
        let byte = |i: u64| {
            // SAFETY: a byte of the run, which is RAM of this thread.
            unsafe { ram::<u8>(at + i).unwrap().read() }
        };
        assert_eq!((byte(0), byte(4999), byte(5000)), (0xA5, 0xA5, 0));
        RunFrames.give_back(at, RUN);
        assert!((0..RUN).all(|i| byte(i) == 0));
    });
}
