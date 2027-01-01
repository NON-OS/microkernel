// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the ANS over a SART that keeps half an entry and will not
//! drop it: DMA may reach the buffer still, so its memory is kept for good.

use crate::ans_model::{Break, Machine};
use crate::ans_start_tests::{begin, settle, T8132};
use crate::apple::ans_start::{Ended, Phase, Why};
use crate::apple::rtkit_session::SessionError;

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
