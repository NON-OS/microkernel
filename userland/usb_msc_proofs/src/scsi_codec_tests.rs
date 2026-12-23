// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the SCSI commands the driver builds and the answers it reads:
//! INQUIRY, READ CAPACITY and fixed-format sense.

// The SCSI command and response codec: each CDB as the spec lays it out, and
// the INQUIRY, READ CAPACITY(10) and REQUEST SENSE decoders byte-faithful and
// never past their input.

extern crate alloc;

use crate::scsi;
use alloc::vec::Vec;

#[test]
fn test_unit_ready_is_an_all_zero_six_byte_cdb() {
    assert_eq!(scsi::test_unit_ready(), ([0u8; 16], 6));
}

#[test]
fn request_sense_carries_its_allocation_length() {
    let (cdb, len) = scsi::request_sense(18);
    assert_eq!(len, 6);
    assert_eq!(cdb[0], 0x03);
    assert_eq!(cdb[4], 18);
}

// Device-controlled response decoders.

#[test]
fn inquiry_data_decodes_the_device_identity() {
    let mut raw = [0u8; 36];
    raw[0] = 0x00; // direct-access block device
    raw[1] = 0x80; // removable medium
    raw[2] = 0x06; // SPC-4
    raw[8..16].copy_from_slice(b"NONOS   ");
    raw[16..32].copy_from_slice(b"MASS STORAGE    ");
    raw[32..36].copy_from_slice(b"0001");
    let d = scsi::parse_inquiry(&raw).unwrap();
    assert_eq!(d.peripheral_type, 0x00);
    assert!(d.removable);
    assert_eq!(d.version, 0x06);
    assert_eq!(&d.vendor, b"NONOS   ");
    assert_eq!(&d.product, b"MASS STORAGE    ");
    assert_eq!(&d.revision, b"0001");
    raw[1] = 0x00;
    assert!(!scsi::parse_inquiry(&raw).unwrap().removable);
    assert!(scsi::parse_inquiry(&raw[..20]).is_none());
}

#[test]
fn read_capacity_decodes_a_4k_geometry() {
    let mut raw = [0u8; 8];
    raw[0..4].copy_from_slice(&0x0003_A97Fu32.to_be_bytes()); // last LBA, big-endian
    raw[4..8].copy_from_slice(&4096u32.to_be_bytes()); // 4Kn block length
    let cap = scsi::parse_capacity(&raw).unwrap();
    assert_eq!(cap.last_lba, 0x0003_A97F);
    assert_eq!(cap.block_len, 4096);
    assert_eq!(cap.block_count(), 0x0003_A97F + 1);
    assert_eq!(cap.capacity_bytes(), (0x0003_A97Fu64 + 1) * 4096);
    assert!(scsi::parse_capacity(&raw[..4]).is_none());
}

#[test]
fn sense_data_decodes_fixed_format_and_refuses_the_rest() {
    let mut raw = [0u8; 18];
    raw[0] = 0x70; // current, fixed format
    raw[2] = 0x06; // UNIT ATTENTION
    raw[12] = 0x28; // NOT READY TO READY CHANGE
    raw[13] = 0x00;
    let s = scsi::parse_sense(&raw).unwrap();
    assert_eq!((s.sense_key, s.asc, s.ascq), (0x06, 0x28, 0x00));
    let mut desc = raw;
    desc[0] = 0x72; // descriptor-format sense is not decoded here
    assert!(scsi::parse_sense(&desc).is_none());
    assert!(scsi::parse_sense(&raw[..10]).is_none());
}

#[test]
fn response_decoders_never_panic_on_hostile_bytes() {
    fn xs(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    for seed in 1..200_000u64 {
        let mut s = seed;
        let len = (xs(&mut s) % 40) as usize;
        let raw: Vec<u8> = (0..len).map(|_| (xs(&mut s) & 0xff) as u8).collect();
        let _ = scsi::parse_inquiry(&raw);
        let _ = scsi::parse_capacity(&raw);
        if let Some(sense) = scsi::parse_sense(&raw) {
            assert!(sense.sense_key <= 0x0f);
        }
    }
}
