// NONOS Operating System
//! A clear data frame stays clear whatever the status bits say: the
//! firmware's cipher and MIC bits mean something only for a frame that
//! was protected on the air.

use crate::gen3::rx_data::{parse, RxMpdu};
use crate::gen3::rx_frame::DESC_LEN;

const OK: u32 = 0x3;
const SEC_CCM: u32 = 2 << 8;
const MIC_OK: u32 = 1 << 6;

#[test]
fn status_bits_never_make_a_clear_frame_decrypted() {
    let mut frame = 0x0208u16.to_le_bytes().to_vec();
    frame.extend_from_slice(&[0u8; 22]);
    frame.extend_from_slice(b"\xAA\xAA\x03\x00\x00\x00\x88\x8Eclear");
    let mut p = vec![0u8; DESC_LEN];
    p[0..2].copy_from_slice(&(frame.len() as u16).to_le_bytes());
    p[12..16].copy_from_slice(&(OK | SEC_CCM | MIC_OK).to_le_bytes());
    p.extend_from_slice(&frame);
    assert_eq!(parse(&p), Some(RxMpdu { frame, decrypted: false }));
}
