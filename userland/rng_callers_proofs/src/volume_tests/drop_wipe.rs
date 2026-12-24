//! A volume state dropped takes its key with it (state.rs): run in place on
//! a state the test still owns, its drop leaves every byte of the key it
//! held zero. The key is compared with zero only; it is never shown.

use super::super::format_volume::format_volume;
use super::super::state::VOLUME;
use super::turn;
use crate::stand_in::rng;
use core::mem::ManuallyDrop;

#[test]
fn a_dropped_volume_state_reads_all_zero_where_its_key_was() {
    let _turn = turn();
    rng::fail_from(None);
    format_volume([3; 16]).expect("formatted");
    let state = VOLUME.write().take().expect("the volume is open");
    assert!(state.key.iter().any(|&b| b != 0), "a key was drawn");
    let mut held = ManuallyDrop::new(state);
    // SAFETY: `held` owns the state and is never used as one again; only
    // its key's bytes, which need no drop, are read after.
    unsafe { core::ptr::drop_in_place(&mut *held) };
    // SAFETY: the key's 32 bytes are still owned by `held`, whose memory
    // lives to the end of this test; a plain byte array has no invariant.
    let key = unsafe { core::ptr::addr_of!(held.key).read_volatile() };
    assert!(key.iter().all(|&b| b == 0), "the key outlived its state");
}
