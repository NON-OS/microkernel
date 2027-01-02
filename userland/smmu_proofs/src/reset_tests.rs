// NONOS Operating System (AGPL-3.0-or-later)
//! The registers of a unit in service, as numbers of the SMMUv3
//! architecture (Arm IHI 0070, chapter 6), and the order they are written
//! in: off first, the queues before translation.

use crate::bench::*;
use crate::smmu::bring_up;
use crate::watch::{COMMANDS, CR0_SEEN, STUCK};

const CR0: u64 = 0x20;
const CR0ACK: u64 = 0x24;
const GBPA: u64 = 0x44;

fn alone(test: impl FnOnce() + Send) {
    crate::driver_tests::unit_alone(|| {
        describe_unit();
        test();
    });
}

#[test]
fn a_unit_in_service_holds_these_values() {
    alone(|| {
        bring_up().unwrap();
        // SMMUEN, EVENTQEN, CMDQEN.
        assert_eq!(get::<u32>(CR0), 0b1101);
        // Tables and queues inner shareable and write-back.
        assert_eq!(get::<u32>(0x28), 0xd75);
        // RECINVSID and PTM.
        assert_eq!(get::<u32>(0x2c), 0b110);
        assert_eq!(get::<u32>(GBPA), 1 << 20);
        assert_eq!(get::<u32>(0x50), 0b101);
        // RA above the addresses; two levels, split at 6, 15 bits of stream.
        for base in [0x80, 0x90, 0xa0] {
            assert_eq!(get::<u64>(base) >> 52, 1 << 10, "{base:#x}");
        }
        assert_eq!(get::<u32>(0x88), 1 << 16 | 6 << 6 | 15);
        // 256 commands, 128 events.
        assert_eq!((get::<u64>(0x90) & 0x1f, get::<u64>(0xa0) & 0x1f), (8, 7));
    });
}

#[test]
fn a_unit_firmware_left_on_goes_off_before_anything_else() {
    alone(|| {
        reg(CR0, 1);
        reg(CR0ACK, 1);
        bring_up().unwrap();
        let mut seen = CR0_SEEN.take();
        seen.dedup();
        assert_eq!(seen, [0, 0b1000, 0b1100, 0b1101]);
        // CFGI_ALL, TLBI_NSNH_ALL, SYNC.
        assert_eq!(COMMANDS.take(), [0x04, 0x30, 0x46]);
    });
}

#[test]
fn a_unit_that_does_not_answer_is_never_turned_on() {
    for (at, why) in [(CR0ACK, "CR0"), (GBPA, "GBPA")] {
        alone(|| {
            reg(CR0, 1);
            reg(CR0ACK, 1);
            STUCK.set(Some(at));
            assert!(bring_up().unwrap_err().contains(why));
            assert_eq!(get::<u32>(CR0), 0, "{why}");
        });
    }
}

#[test]
fn a_unit_that_does_not_see_the_caches_is_not_written_to() {
    crate::driver_tests::unit_alone(|| {
        describe_as(false, 106, 109);
        assert!(bring_up().unwrap_err().contains("dma-coherent"));
        assert_eq!((get::<u32>(0x28), get::<u32>(GBPA)), (0, 0));
    });
}
