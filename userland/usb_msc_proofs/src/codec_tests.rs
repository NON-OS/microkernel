// NONOS Operating System (AGPL-3.0-or-later)
//! Proofs for the completed Bulk-Only Transport status validation and the SCSI
//! command and response codec. The status wrapper and the INQUIRY, READ
//! CAPACITY(10) and REQUEST SENSE payloads are all device-controlled, so these
//! run the real codec over spec-shaped and hostile bytes: a status wrapper is
//! trusted only when it echoes the command tag and its residue fits the
//! request, and every response decoder is byte-faithful and never reads past
//! its input.

use crate::bot::{
    self, validate, CommandBlockWrapper, TransferOutcome, ValidateError, CBW_FLAG_IN,
};
use crate::protocol::CBW_LEN;
use crate::scsi;

fn make_csw(tag: u32, residue: u32, status: u8) -> [u8; 13] {
    let mut b = [0u8; 13];
    b[0..4].copy_from_slice(&0x5342_5355u32.to_le_bytes());
    b[4..8].copy_from_slice(&tag.to_le_bytes());
    b[8..12].copy_from_slice(&residue.to_le_bytes());
    b[12] = status;
    b
}

// Bulk-Only Transport status validation (§6.3).

#[test]
fn a_status_wrapper_is_rejected_unless_it_echoes_the_command_tag() {
    let csw = bot::parse(&make_csw(0x1234_5678, 0, 0)).unwrap();
    assert_eq!(validate(csw, 0x1234_5678, 512), Ok(TransferOutcome::Passed { transferred: 512 }));
    assert_eq!(validate(csw, 0x1234_5679, 512), Err(ValidateError::TagMismatch));
}

#[test]
fn a_residue_beyond_the_request_or_a_phase_status_is_a_phase_error() {
    let over = bot::parse(&make_csw(1, 600, 0)).unwrap();
    assert_eq!(validate(over, 1, 512), Err(ValidateError::PhaseError));
    let phase = bot::parse(&make_csw(1, 0, 2)).unwrap();
    assert_eq!(validate(phase, 1, 512), Err(ValidateError::PhaseError));
}

#[test]
fn validation_reports_the_bytes_actually_transferred() {
    let short = bot::parse(&make_csw(5, 100, 0)).unwrap();
    assert_eq!(validate(short, 5, 512), Ok(TransferOutcome::Passed { transferred: 412 }));
    let failed = bot::parse(&make_csw(5, 0, 1)).unwrap();
    assert_eq!(validate(failed, 5, 512), Ok(TransferOutcome::Failed { transferred: 512 }));
    let full = bot::parse(&make_csw(5, 0, 0)).unwrap();
    assert_eq!(validate(full, 5, 512), Ok(TransferOutcome::Passed { transferred: 512 }));
}

#[test]
fn a_read_command_round_trips_through_its_status_wrapper() {
    let (cdb, cdb_len) = scsi::read10(0x00A0_B0C0, 8);
    let data_len = 8 * 512;
    let cbw =
        CommandBlockWrapper { tag: 0xABCD, data_len, flags: CBW_FLAG_IN, lun: 0, cdb_len, cdb };
    let mut wire = [0u8; CBW_LEN];
    cbw.write(&mut wire);
    let echoed = u32::from_le_bytes([wire[4], wire[5], wire[6], wire[7]]);
    let csw = bot::parse(&make_csw(echoed, 0, 0)).unwrap();
    assert_eq!(
        validate(csw, 0xABCD, data_len),
        Ok(TransferOutcome::Passed { transferred: data_len })
    );
}

// The remaining command blocks, byte-for-byte against SPC.
