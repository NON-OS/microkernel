// NONOS Operating System (AGPL-3.0-or-later)
//! What a look at the notification endpoint says of the device being there,
//! and when the device is asked besides.

use crate::mock::MockBus;
use crate::xhci::{E_IO, E_PIPE};
use crate::{Present, Setup};

/// After a look that saw `came`, a device that answers GET_STATUS with
/// `answer`: what is known, and how often it was asked.
fn after(p: &mut Present, came: Option<bool>, answer: Result<(), i32>) -> (Said, usize) {
    let mut bus = MockBus::new(Box::new(move |_| answer.map(|()| vec![1, 0])));
    let said = p.after(&mut bus, came);
    let asked = bus.0.borrow().calls.len();
    (said, asked)
}
type Said = Option<Result<(), i32>>;

#[test]
fn a_device_is_asked_only_when_its_endpoint_does_not_tell() {
    let mut p = Present::default();
    assert_eq!(after(&mut p, Some(true), Err(E_IO)), (Some(Ok(())), 0), "it spoke");
    assert_eq!(after(&mut p, Some(false), Err(E_IO)), (None, 0), "silence is no answer");
    assert_eq!(after(&mut p, None, Ok(())), (Some(Ok(())), 1), "a failed look asks");
    assert_eq!(after(&mut p, None, Err(E_PIPE)), (Some(Ok(())), 1), "a STALL is an answer");
    assert_eq!(after(&mut p, None, Err(E_IO)), (Some(Err(E_IO)), 1));
}

#[test]
fn after_a_miss_silence_is_asked_about_until_it_answers() {
    let mut p = Present::default();
    for _ in 0..3 {
        assert_eq!(after(&mut p, None, Err(E_IO)), (Some(Err(E_IO)), 1));
        assert_eq!(after(&mut p, Some(false), Err(E_IO)), (Some(Err(E_IO)), 1));
    }
    assert_eq!(after(&mut p, Some(false), Ok(())), (Some(Ok(())), 1));
    assert_eq!(after(&mut p, Some(false), Err(E_IO)), (None, 0), "no doubt is left");
    assert_eq!(after(&mut p, None, Err(E_IO)).1, 1);
    assert_eq!(after(&mut p, Some(true), Err(E_IO)), (Some(Ok(())), 0));
    assert_eq!(after(&mut p, Some(false), Err(E_IO)), (None, 0), "nor after it spoke");
}

#[test]
fn the_request_is_get_status_of_the_device() {
    let s = Setup::device_status();
    assert_eq!((s.request_type, s.request, s.value, s.index), (0x80, 0, 0, 0));
}
