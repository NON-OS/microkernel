use nonos_libc::ipc_call;

use crate::clients::wait::CALL_WAIT_MS;

use nonos_libc::{INPUT_KIND_BUTTON_DOWN, INPUT_KIND_TOUCH, INPUT_KIND_WHEEL};

use crate::protocol::{
    encode_request, OP_GRAB_RELEASE, OP_GRAB_REQUEST, OP_SUBSCRIBE, REQ_HDR_LEN,
};

const KIND_MASK_KEYS: u32 = 0b11;
/// Motion is left to the router, which moves the cursor by it.
const KIND_MASK_CLICKS: u32 =
    1 << INPUT_KIND_BUTTON_DOWN | 1 << INPUT_KIND_WHEEL | 1 << INPUT_KIND_TOUCH;
const BODY_LEN: usize = 8;
const STATUS_LEN: usize = 4;

fn call_status(router_port: u32, tx: &[u8]) -> Result<(), i32> {
    let mut rx = [0u8; REQ_HDR_LEN + STATUS_LEN];
    let rc = ipc_call(router_port as u64, tx, &mut rx[..], CALL_WAIT_MS);
    if rc < (REQ_HDR_LEN + STATUS_LEN) as i64 {
        return Err(-11);
    }
    let status =
        i32::from_le_bytes(rx[REQ_HDR_LEN..REQ_HDR_LEN + STATUS_LEN].try_into().map_err(|_| -11)?);
    if status == 0 {
        Ok(())
    } else {
        Err(status)
    }
}

/// Ask `op` of the kinds in `mask`.
fn ask(router_port: u32, op: u16, request_id: u32, mask: u32) -> Result<(), i32> {
    let mut body = [0u8; BODY_LEN];
    body[0..4].copy_from_slice(&mask.to_le_bytes());
    let mut buf = [0u8; REQ_HDR_LEN + BODY_LEN];
    let n = encode_request(&mut buf, op, request_id, &body);
    call_status(router_port, &buf[..n])
}

pub fn subscribe(router_port: u32, request_id: u32) -> Result<(), i32> {
    ask(router_port, OP_SUBSCRIBE, request_id, KIND_MASK_KEYS)
}

pub fn grab_keyboard(router_port: u32, request_id: u32) -> Result<(), i32> {
    ask(router_port, OP_GRAB_REQUEST, request_id, KIND_MASK_KEYS)
}

/// The buttons, the wheel and touches, each with where the cursor stands.
pub fn grab_clicks(router_port: u32, request_id: u32) -> Result<(), i32> {
    ask(router_port, OP_GRAB_REQUEST, request_id, KIND_MASK_CLICKS)
}

/// Give back every grab.
pub fn release(router_port: u32, request_id: u32) -> Result<(), i32> {
    let mut buf = [0u8; REQ_HDR_LEN];
    let n = encode_request(&mut buf, OP_GRAB_RELEASE, request_id, &[]);
    call_status(router_port, &buf[..n])
}
