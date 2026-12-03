// The net.sockets protocol: one synchronous IPC call per operation, the same
// frames std::net and mio's NONOS backend send.

use std::io;
use std::net::SocketAddr;

const SK_NAME: &[u8] = b"net.sockets";
const SK_MAGIC: u32 = 0x4E53_4B54;
pub(crate) const BODY: usize = 20;
const CALL_MS: u64 = 2_000;
/// A blocking connect or accept waits this long for the stack.
pub(crate) const BLOCKING_MS: u64 = 30_000;

pub(crate) const OP_SOCKET: u16 = 2;
pub(crate) const OP_BIND: u16 = 3;
pub(crate) const OP_LISTEN: u16 = 4;
pub(crate) const OP_ACCEPT: u16 = 5;
pub(crate) const OP_CONNECT: u16 = 6;
pub(crate) const OP_CONNECT_NB: u16 = 14;
pub(crate) const OP_GETSOCKOPT: u16 = 10;

pub(crate) const KIND_STREAM: u16 = 1;
pub(crate) const KIND_DGRAM: u16 = 2;
const FAMILY_V4: u16 = 4;

const fn tag4(b: &[u8; 4]) -> u64 {
    (b[0] as u64) | ((b[1] as u64) << 8) | ((b[2] as u64) << 16) | ((b[3] as u64) << 24)
}

#[inline]
unsafe fn sys6(n: u64, a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> i64 {
    let ret: i64;
    // SAFETY: the NONOS syscall ABI on each architecture: x86_64 syscall (rax,
    // rdi..r9, burning rcx and r11), aarch64 svc #0 (x8, x0..x5), riscv64
    // ecall (a7, a0..a5); the caller passes valid buffers.
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!("syscall", inlateout("rax") n as i64 => ret, in("rdi") a, in("rsi") b,
            in("rdx") c, in("r10") d, in("r8") e, in("r9") f,
            lateout("rcx") _, lateout("r11") _, options(nostack));
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!("svc #0", inlateout("x0") a => ret, in("x1") b, in("x2") c,
            in("x3") d, in("x4") e, in("x5") f, in("x8") n, options(nostack));
        #[cfg(target_arch = "riscv64")]
        core::arch::asm!("ecall", inlateout("a0") a => ret, in("a1") b, in("a2") c,
            in("a3") d, in("a4") e, in("a5") f, in("a7") n, options(nostack));
    }
    ret
}

fn port() -> io::Result<u32> {
    let (mut port, mut owner) = (0u32, 0u32);
    // SAFETY: two u32 out-slots and the service name.
    let rc = unsafe {
        sys6(tag4(b"MSVL"), SK_NAME.as_ptr() as u64, SK_NAME.len() as u64,
            &mut port as *mut u32 as u64, &mut owner as *mut u32 as u64, 0, 0)
    };
    if rc == 0 {
        Ok(port)
    } else {
        Err(io::Error::new(io::ErrorKind::NotConnected, "net.sockets is not running"))
    }
}

// The service's error codes (capsule_net_sockets/src/protocol/errno.rs), mapped
// as std's NONOS transport and the C library map them (abi/services.toml).
pub(crate) fn error(code: u16) -> io::Error {
    let (kind, what) = match code {
        5 => (io::ErrorKind::InvalidInput, "no such socket"),
        // One code for a reset, a dead link and the handshake deadline alike,
        // so neither ConnectionRefused nor TimedOut would be true of it.
        6 => (io::ErrorKind::NotConnected, "the connection was not established (refused, reset or timed out)"),
        7 => (io::ErrorKind::QuotaExceeded, "the socket table is full"),
        8 => (io::ErrorKind::Unsupported, "address family not supported"),
        9 => (io::ErrorKind::Unsupported, "socket type not supported"),
        10 => (io::ErrorKind::InvalidInput, "socket not bound"),
        12 => (io::ErrorKind::NotConnected, "socket not connected"),
        13 => (io::ErrorKind::InvalidInput, "the socket is already bound"),
        14 => (io::ErrorKind::AddrNotAvailable, "bad address"),
        15 => (io::ErrorKind::PermissionDenied, "name refused"),
        16 => (io::ErrorKind::HostUnreachable, "no DNS service to resolve the name"),
        18 => (io::ErrorKind::ConnectionRefused, "the peer refused the connection"),
        19 => (io::ErrorKind::TimedOut, "the connection was not established in time"),
        _ => (io::ErrorKind::Other, "net.sockets refused the request"),
    };
    io::Error::new(kind, what)
}

pub(crate) fn call(op: u16, body: &[u8], reply: usize, timeout_ms: u64) -> io::Result<Vec<u8>> {
    match call_status(op, body, reply, timeout_ms)? {
        Ok(rx) => Ok(rx),
        Err(code) => Err(error(code)),
    }
}

/// `call`, handing back a refusal's status for the callers that act on it.
pub(crate) fn call_status(op: u16, body: &[u8], reply: usize, timeout_ms: u64) -> io::Result<Result<Vec<u8>, u16>> {
    let port = port()?;
    let mut tx = Vec::with_capacity(BODY + body.len());
    tx.extend_from_slice(&SK_MAGIC.to_le_bytes());
    tx.extend_from_slice(&1u16.to_le_bytes());
    tx.extend_from_slice(&op.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());
    tx.extend_from_slice(&(body.len() as u32).to_le_bytes());
    tx.extend_from_slice(body);
    let mut rx = vec![0u8; BODY + reply];
    // SAFETY: tx and rx outlive the call.
    let n = unsafe {
        sys6(tag4(b"MICL"), port as u64, tx.as_ptr() as u64, tx.len() as u64,
            rx.as_mut_ptr() as u64, rx.len() as u64, timeout_ms)
    };
    if n == -110 {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "net.sockets did not answer in time"));
    }
    if n < BODY as i64 {
        return Err(io::Error::new(io::ErrorKind::Other, "net.sockets call failed"));
    }
    let code = u16::from_le_bytes([rx[8], rx[9]]);
    if code != 0 {
        return Ok(Err(code));
    }
    rx.truncate(n as usize);
    Ok(Ok(rx))
}

pub(crate) fn quick(op: u16, body: &[u8], reply: usize) -> io::Result<Vec<u8>> {
    call(op, body, reply, CALL_MS)
}

pub(crate) fn u32_at(rx: &[u8], off: usize) -> u32 {
    rx.get(off..off + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub(crate) fn endpoint(handle: u32, addr: SocketAddr) -> io::Result<[u8; 10]> {
    let SocketAddr::V4(a) = addr else {
        return Err(io::Error::new(io::ErrorKind::Unsupported, "the NONOS network stack is IPv4 only"));
    };
    let mut b = [0u8; 10];
    b[0..4].copy_from_slice(&handle.to_le_bytes());
    b[4..8].copy_from_slice(&a.ip().octets());
    b[8..10].copy_from_slice(&a.port().to_le_bytes());
    Ok(b)
}

pub(crate) fn open(kind: u16) -> io::Result<u32> {
    let mut body = [0u8; 4];
    body[0..2].copy_from_slice(&FAMILY_V4.to_le_bytes());
    body[2..4].copy_from_slice(&kind.to_le_bytes());
    let rx = quick(OP_SOCKET, &body, 8)?;
    Ok(u32_at(&rx, BODY))
}
