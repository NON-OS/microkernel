// NONOS Operating System (AGPL-3.0-or-later)
//! The OS log of a coprocessor session asks for its buffer in bytes, is
//! given one at its page number, and is refused a second.

use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::{Event, SessionError};
use crate::asc_mailbox_tests::Model;
use crate::rtkit_session_tests::{booted, sent, Mapper};

#[test]
fn the_os_log_is_given_one_buffer() {
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = booted(&model, &mut b);
    let ask = ((1 << 56) | (0x4000 << 36), u64::from(ep::OSLOG));
    model.to_ap.borrow_mut().extend([ask, ask]);
    assert_eq!(s.poll(&mut b), Ok(Event::Handled));
    assert_eq!(b.0, [(ep::OSLOG, 0x4000, None)]);
    assert_eq!(sent(&model), [(ask.0 | 0x100, ask.1)], "its first page, at 1 MiB");
    assert_eq!(s.poll(&mut b), Err(SessionError::BadBuffer(ep::OSLOG)));
    assert_eq!(b.0.len(), 1, "no second one taken");
}
