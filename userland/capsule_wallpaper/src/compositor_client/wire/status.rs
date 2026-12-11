use alloc::vec::Vec;

use nonos_libc::ipc_call;

use super::{
    build_request, reply::decode_status, BOOT_REPLY_TIMEOUT_MS, CALL_REPLY_TIMEOUT_MS, ETIMEDOUT,
    NCMP_HDR_LEN, TIMED_OUT,
};

pub(crate) fn call(
    compositor_port: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
) -> Result<i32, &'static str> {
    call_within(compositor_port, op, request_id, payload, CALL_REPLY_TIMEOUT_MS)
}

pub(crate) fn call_boot(
    compositor_port: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
) -> Result<i32, &'static str> {
    call_within(compositor_port, op, request_id, payload, BOOT_REPLY_TIMEOUT_MS)
}

/// A call given `timeout_ms` for its answer; `TIMED_OUT` when none came.
pub(crate) fn call_within(
    compositor_port: u32,
    op: u16,
    request_id: u32,
    payload: &[u8],
    timeout_ms: u64,
) -> Result<i32, &'static str> {
    let mut tx = Vec::with_capacity(NCMP_HDR_LEN + payload.len());
    build_request(&mut tx, op, request_id, payload);
    let mut rx = [0u8; NCMP_HDR_LEN + 4];
    let rc = ipc_call(compositor_port as u64, &tx, &mut rx[..], timeout_ms);
    if rc == ETIMEDOUT {
        return Err(TIMED_OUT);
    }
    decode_status(&rx, op, request_id, rc)
}
