use alloc::vec::Vec;

use nonos_libc::ipc_call;

use super::{build_request, reply::decode_status_payload, BOOT_REPLY_TIMEOUT_MS, NCMP_HDR_LEN};

pub(crate) fn call_payload_boot(
    compositor_port: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
    body: &mut [u8],
) -> Result<i32, &'static str> {
    let mut tx = Vec::with_capacity(NCMP_HDR_LEN + payload.len());
    build_request(&mut tx, op, request_id, payload);
    let mut rx = alloc::vec![0u8; NCMP_HDR_LEN + 4 + body.len()];
    let rc = ipc_call(compositor_port as u64, &tx, &mut rx[..], BOOT_REPLY_TIMEOUT_MS);
    decode_status_payload(&rx, op, request_id, body, rc)
}
