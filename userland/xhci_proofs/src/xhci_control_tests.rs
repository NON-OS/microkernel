// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the control transfer TRBs: the setup, data and status stages
//! encode as xHCI gives them.

// The control-transfer stages, against xHCI spec section 6.4.1 and the USB
// GET_DESCRIPTOR request layout, and the cycle bit that hands each TRB over.

use crate::constants::{
    TRB_CYCLE, TRB_DIR_IN, TRB_IDT, TRB_IOC, TRB_TYPE_DATA_STAGE, TRB_TYPE_SETUP_STAGE,
    TRB_TYPE_STATUS_STAGE, TRT_IN_DATA,
};
use crate::trb::builders::data_stage::data_stage_in;
use crate::trb::builders::setup_stage::setup_stage_get_descriptor_typed;
use crate::trb::builders::status_stage::status_stage_out;
use crate::trb::Trb;
use crate::xhci_tests::xorshift;

// The control-transfer stages, against xHCI spec section 6.4.1 and the USB
// GET_DESCRIPTOR request layout.

#[test]
fn the_setup_stage_encodes_a_get_descriptor_request() {
    for (desc_type, desc_index, length) in [(1u8, 0u8, 18u16), (2, 0, 9), (2, 0, 512), (3, 2, 255)]
    {
        for cycle in [false, true] {
            let trb = setup_stage_get_descriptor_typed(desc_type, desc_index, length, cycle);
            // d0: bmRequestType 0x80 (device-to-host), bRequest 0x06
            // (GET_DESCRIPTOR), wValue = type << 8 | index.
            assert_eq!(trb.d0 & 0xFF, 0x80);
            assert_eq!((trb.d0 >> 8) & 0xFF, 0x06);
            assert_eq!((trb.d0 >> 16) & 0xFFFF, ((desc_type as u32) << 8) | desc_index as u32);
            // d1: wIndex 0, wLength in the upper half.
            assert_eq!(trb.d1 & 0xFFFF, 0);
            assert_eq!(trb.d1 >> 16, length as u32);
            // d2: a setup packet is always 8 bytes on the wire.
            assert_eq!(trb.d2, 8);
            // d3: immediate data, IN data transfer type, setup-stage type,
            // and the caller's cycle bit.
            assert_ne!(trb.d3 & TRB_IDT, 0);
            assert_eq!(trb.d3 & TRT_IN_DATA, TRT_IN_DATA);
            assert_eq!(trb.get_type(), TRB_TYPE_SETUP_STAGE);
            assert_eq!(trb.get_cycle(), cycle);
        }
    }
}

#[test]
fn the_data_stage_carries_the_buffer_and_direction() {
    for seed in 1..50_000u64 {
        let mut s = seed;
        let phys = xorshift(&mut s);
        let length = (xorshift(&mut s) & 0xffff) as u16;
        let cycle = seed % 2 == 0;
        let trb = data_stage_in(phys, length, cycle);
        assert_eq!(trb.get_pointer(), phys);
        assert_eq!(trb.d2 & 0x1_FFFF, length as u32);
        assert_eq!(trb.get_type(), TRB_TYPE_DATA_STAGE);
        assert_ne!(trb.d3 & TRB_DIR_IN, 0, "an IN data stage must set the direction bit");
        assert_eq!(trb.get_cycle(), cycle);
    }
}

#[test]
fn the_status_stage_completes_with_an_interrupt() {
    for cycle in [false, true] {
        let trb = status_stage_out(cycle);
        assert_eq!(trb.get_type(), TRB_TYPE_STATUS_STAGE);
        assert_ne!(trb.d3 & TRB_IOC, 0, "the status stage must interrupt on completion");
        assert_eq!(trb.d3 & TRB_DIR_IN, 0, "an OUT status stage carries no IN bit");
        assert_eq!(trb.get_cycle(), cycle);
        assert_eq!(trb.get_pointer(), 0);
    }
}

#[test]
fn the_cycle_bit_is_the_ownership_handshake() {
    // has_event compares the TRB cycle bit against the consumer cycle; the
    // extraction must therefore see exactly what a producer writes.
    let mut trb = Trb::zero();
    assert!(!trb.get_cycle());
    trb.d3 |= TRB_CYCLE;
    assert!(trb.get_cycle());
}
