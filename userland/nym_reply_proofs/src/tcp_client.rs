// NONOS Operating System (AGPL-3.0-or-later)

//! A net.tcp client that keeps every write by stream and answers reads from
//! what a test queued, so the proofs see exactly what reached the socket.

use std::sync::Mutex;

pub static WRITTEN: Mutex<Vec<(u32, Vec<u8>)>> = Mutex::new(Vec::new());
pub static QUEUED: Mutex<Vec<(u32, Vec<u8>)>> = Mutex::new(Vec::new());

pub fn send_all(_port: u32, handle: u32, payload: &[u8]) -> Result<(), u16> {
    WRITTEN.lock().unwrap().push((handle, payload.to_vec()));
    Ok(())
}

pub fn recv(_port: u32, handle: u32, out: &mut [u8]) -> Result<usize, u16> {
    let mut q = QUEUED.lock().unwrap();
    let Some(i) = q.iter().position(|(h, _)| *h == handle) else { return Ok(0) };
    let (_, bytes) = q.remove(i);
    let n = bytes.len().min(out.len());
    out[..n].copy_from_slice(&bytes[..n]);
    Ok(n)
}

/// Everything written on `handle`, in order.
pub fn written(handle: u32) -> Vec<Vec<u8>> {
    WRITTEN.lock().unwrap().iter().filter(|(h, _)| *h == handle).map(|(_, b)| b.clone()).collect()
}
