// The socket handle a net.sockets reply carries, with no system call in it,
// so a host proof (userland/mio_ready_proofs) drives every path.
//
// A success reply carries a 4-byte handle after the header, and handles start
// at 1. A reply shorter than that used to read as handle 0, which open_socket
// and accept then registered as a socket (NKA-2026-143). Either is now no
// handle at all.

// The handle at `off` in `reply`: None when the reply ends before its four
// bytes or carries 0, which net.sockets never hands out.
pub(super) fn handle_at(reply: &[u8], off: usize) -> Option<u32> {
    let b = reply.get(off..off.checked_add(4)?)?;
    match u32::from_le_bytes([b[0], b[1], b[2], b[3]]) {
        0 => None,
        h => Some(h),
    }
}
