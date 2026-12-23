// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the command block wrapper: a block request is bounded, a read
//! becomes a big-endian CBW, and the fixed CDBs carry their opcodes.

// A block request from IPC is bounded before it becomes a SCSI command, and
// the command block wrapper and fixed CDBs carry their fields as the spec says.

use crate::bot::{CommandBlockWrapper, CBW_FLAG_IN};
use crate::protocol::{E_INVAL, E_OVERFLOW, MAX_TRANSFER_BLOCKS};
use crate::scsi;
use crate::tests::msc_tests::xorshift;

// Block requests: attacker-controlled LBA and block count over IPC.

#[test]
fn block_request_is_bounded_and_faithful() {
    let body = |lba: u32, blocks: u16| {
        let mut b = [0u8; 6];
        b[0..4].copy_from_slice(&lba.to_le_bytes());
        b[4..6].copy_from_slice(&blocks.to_le_bytes());
        b
    };
    assert_eq!(scsi::block_request(&body(7, 1)), Ok((7, 1)));
    assert_eq!(
        scsi::block_request(&body(u32::MAX, MAX_TRANSFER_BLOCKS)),
        Ok((u32::MAX, MAX_TRANSFER_BLOCKS))
    );
    assert_eq!(scsi::block_request(&body(0, 0)).err(), Some(E_INVAL));
    assert_eq!(scsi::block_request(&body(0, MAX_TRANSFER_BLOCKS + 1)).err(), Some(E_OVERFLOW));
    for len in (0..6).chain(7..10) {
        assert_eq!(scsi::block_request(&vec![0u8; len]).err(), Some(E_INVAL), "length {len}");
    }
}

// The read path composition: a validated request becomes a CBW whose transfer
// length cannot overflow and whose CDB carries the fields big-endian, as
// SBC-2 specifies.

#[test]
fn a_validated_read_becomes_a_bounded_big_endian_cbw() {
    for seed in 1..50_000u64 {
        let mut s = seed;
        let mut body = [0u8; 6];
        for b in body.iter_mut() {
            *b = (xorshift(&mut s) & 0xff) as u8;
        }
        let Ok((lba, blocks)) = scsi::block_request(&body) else { continue };
        let data_len = u32::from(blocks) * 512;
        assert!(data_len <= u32::from(MAX_TRANSFER_BLOCKS) * 512);

        let (cdb, cdb_len) = scsi::read10(lba, blocks);
        assert_eq!(cdb_len, 10);
        assert_eq!(cdb[0], 0x28);
        assert_eq!(u32::from_be_bytes([cdb[2], cdb[3], cdb[4], cdb[5]]), lba);
        assert_eq!(u16::from_be_bytes([cdb[7], cdb[8]]), blocks);

        let cbw =
            CommandBlockWrapper { tag: 9, data_len, flags: CBW_FLAG_IN, lun: 0, cdb_len, cdb };
        let mut out = [0u8; 31];
        cbw.write(&mut out);
        assert_eq!(u32::from_le_bytes([out[0], out[1], out[2], out[3]]), 0x4342_5355);
        assert_eq!(u32::from_le_bytes([out[8], out[9], out[10], out[11]]), data_len);
        assert_eq!(out[12], CBW_FLAG_IN);
        assert_eq!(out[14], 10);
        assert_eq!(&out[15..31], &cdb);
    }
}

#[test]
fn the_fixed_cdbs_match_their_spec_opcodes() {
    let (inq, inq_len) = scsi::inquiry();
    assert_eq!((inq[0], inq[4], inq_len), (0x12, 36, 6));
    let (cap, cap_len) = scsi::read_capacity10();
    assert_eq!((cap[0], cap_len), (0x25, 10));
    let (wr, wr_len) = scsi::write10(0x0102_0304, 0x0506);
    assert_eq!((wr[0], wr_len), (0x2A, 10));
    assert_eq!(&wr[2..6], &[0x01, 0x02, 0x03, 0x04]);
    assert_eq!(&wr[7..9], &[0x05, 0x06]);
}
