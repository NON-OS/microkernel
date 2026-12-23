// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the TRB fields: each is read from the bits the spec gives, and
//! a setter touches only its own; with the generator other tests use.

use crate::trb::Trb;

// A TRB is the 16-byte unit everything crosses the xHCI rings in. The
// device writes event TRBs, so the extraction of completion code, slot id,
// type, and cycle must read exactly the spec fields; the driver writes
// control-transfer TRBs, so the setup, data, and status stages must encode
// exactly the spec layout. A wrong shift here addresses the wrong device
// slot or misreads a transfer result.

pub(crate) fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn event_field_extraction_reads_the_spec_bits() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let trb = Trb {
            d0: xorshift(&mut s) as u32,
            d1: xorshift(&mut s) as u32,
            d2: xorshift(&mut s) as u32,
            d3: xorshift(&mut s) as u32,
        };
        assert_eq!(trb.completion_code(), (trb.d2 >> 24) as u8);
        assert_eq!(trb.slot_id(), (trb.d3 >> 24) as u8);
        assert_eq!(trb.endpoint_id(), ((trb.d3 >> 16) & 0x1F) as u8);
        assert_eq!(trb.get_type(), (trb.d3 >> 10) & 0x3F);
        assert_eq!(trb.get_cycle(), trb.d3 & 1 != 0);
        assert_eq!(trb.get_pointer(), (trb.d0 as u64) | ((trb.d1 as u64) << 32));
    }
}

#[test]
fn setters_touch_only_their_field() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let base = Trb {
            d0: xorshift(&mut s) as u32,
            d1: xorshift(&mut s) as u32,
            d2: xorshift(&mut s) as u32,
            d3: xorshift(&mut s) as u32,
        };
        let ty = xorshift(&mut s) as u32;
        let mut t = base;
        t.set_type(ty);
        assert_eq!(t.get_type(), ty & 0x3F);
        assert_eq!(t.d3 & !(0x3F << 10), base.d3 & !(0x3F << 10), "type must not clobber d3");
        assert_eq!((t.d0, t.d1, t.d2), (base.d0, base.d1, base.d2));

        let len = xorshift(&mut s) as u32;
        let mut t = base;
        t.set_transfer_length(len);
        assert_eq!(t.d2 & 0x1_FFFF, len & 0x1_FFFF);
        assert_eq!(t.d2 >> 17, base.d2 >> 17, "length must not clobber the upper d2 bits");

        let ptr = xorshift(&mut s);
        let mut t = base;
        t.set_pointer(ptr);
        assert_eq!(t.get_pointer(), ptr);

        let mut t = base;
        t.set_cycle(true);
        assert!(t.get_cycle());
        t.set_cycle(false);
        assert!(!t.get_cycle());
        assert_eq!(t.d3 | 1, (base.d3 | 1), "cycle must touch only bit 0");
    }
}
