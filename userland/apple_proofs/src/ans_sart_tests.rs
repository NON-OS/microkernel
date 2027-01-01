// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the ANS over a SART that keeps half an entry and will not
//! drop it: DMA may reach the buffer still, so its memory is kept for good.
//! That of a range the SART refuses whole goes back.

use crate::ans_model::{Break, Dev, Machine};
use crate::ans_start_tests::{begin, settle, T8132};
use crate::apple::ans_start::{Ended, Phase, Why};
use crate::apple::rtkit_session::{Buffers, SessionError};
use crate::apple::sart::{Sart, SartError};
use crate::apple::sart_memory::SartMemory;

#[test]
fn a_buffer_the_sart_may_still_reach_is_kept_for_good() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    m.broken.set(Some(Break::SartSticks));
    assert_eq!(settle(&mut a, &mut 0), Phase::Down);
    let why = Why::Rtkit(SessionError::NoBuffer(1));
    assert_eq!(a.ended(), Some(Ended { why, kept: 1, rings_kept: false }));
    assert_eq!(a.memory().frames().out.len(), 1, "its memory never goes back");
    assert!(a.memory().refused.is_some() && a.memory().sart.held() == 1);
}

#[test]
fn memory_the_sart_refuses_goes_back_at_once() {
    let m = Machine::default();
    let sart = Sart::probe(Dev(&m), b"apple,t6000-sart").unwrap();
    let mut memory = SartMemory::new(sart, m.frames());
    // Every entry is one of the firmware, of memory far off.
    for i in 0..16 {
        m.sart.borrow_mut().extend([(4 * i, 0xff), (0x40 + 4 * i, 0x100 + i), (0x80 + 4 * i, 1)]);
    }
    assert_eq!(memory.give(1, 0x4000, None), None);
    assert_eq!(memory.refused, Some(SartError::Full));
    assert!(memory.frames().out.is_empty());
    assert!(memory.give(1, 0, None).is_none() && memory.frames().out.is_empty());
}
