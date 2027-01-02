// NONOS Operating System (AGPL-3.0-or-later)
//! What the unit records on its own, its events and its global errors: each
//! reaches the log once and its place is given back.

use crate::bench::*;
use crate::driver_tests::alone;
use crate::memory::iommu::IommuDomain;
use crate::watch::LOG;

const GERROR: u64 = 0x60;
const GERRORN: u64 = 0x64;
const EVENTQ_BASE: u64 = 0xa0;
const EVENTQ_PROD: u64 = 0x1_00a8;
const EVENTQ_CONS: u64 = 0x1_00ac;
/// OVFLG in PROD and OVACKFLG in CONS: the unit turns the first when it
/// loses an event, and the loss is new while the two differ.
const LOST: u32 = 1 << 31;
const LOST_LINE: &str = "[SMMU] event queue overflowed; events lost";

/// The unit records a translation fault of `sid` as event number `at`.
fn fault(at: u32, sid: u32, address: u64) {
    let queue = get::<u64>(EVENTQ_BASE) & 0xf_ffff_ffff_f000;
    let event = ram::<[u64; 4]>(queue + u64::from(at % 128) * 32).unwrap();
    // SAFETY: inside the RAM of this thread (`ram`), 8-byte aligned.
    unsafe { event.write_volatile([0x10 | u64::from(sid) << 32, 0, address, 0]) }
}

/// The lines of one call: the driver reads the queue on its way out.
fn call() -> Vec<String> {
    LOG.take();
    std::mem::forget(IommuDomain::allocate().unwrap());
    LOG.take()
}

#[test]
fn each_event_is_said_once_with_its_stream_and_address() {
    alone(|| {
        assert!(call().is_empty());
        fault(0, 70, 0x7f_c060_3000);
        fault(1, 8, 0x1000);
        reg(EVENTQ_PROD, 2);
        let line = |sid, at| format!("[SMMU] event F_TRANSLATION stream={sid:#x} address={at:#x}");
        assert_eq!(call(), [line(70, 0x7f_c060_3000u64), line(8, 0x1000)]);
        assert_eq!(get::<u32>(EVENTQ_CONS), 2);
        assert!(call().is_empty());
    });
}

#[test]
fn a_full_queue_is_emptied_in_one_call() {
    alone(|| {
        for at in 0..128 {
            fault(at, at, 0);
        }
        reg(EVENTQ_PROD, 128);
        assert_eq!(call().len(), 128);
        assert_eq!(get::<u32>(EVENTQ_CONS), 128);
    });
}

#[test]
fn a_loss_is_said_once_and_the_next_one_too() {
    alone(|| {
        for (events, lost) in [(1, LOST), (2, 0)] {
            fault(events - 1, 70, 0);
            reg(EVENTQ_PROD, events | lost);
            let lines = call();
            assert_eq!((lines.len(), lines[0].as_str()), (2, LOST_LINE));
            assert_eq!(get::<u32>(EVENTQ_CONS), events | lost);
            assert!(call().is_empty(), "the same loss");
        }
        reg(EVENTQ_PROD, 2 | LOST);
        assert_eq!(call(), [LOST_LINE], "with no event behind it");
        assert_eq!(get::<u32>(EVENTQ_CONS), 2 | LOST);
    });
}

#[test]
fn a_global_error_is_said_once_and_acknowledged() {
    alone(|| {
        reg(GERROR, 1 << 2);
        assert_eq!(call(), ["[SMMU] global error 0x4"]);
        assert_eq!(get::<u32>(GERRORN), 1 << 2);
        assert!(call().is_empty());
    });
}
