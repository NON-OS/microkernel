// A socket: a descriptor in std's NONOS table, backed by a net.sockets handle.
// Reads, writes and conversions go through std's own NONOS sockets, so a
// Socket, a std::net socket and a mio socket are one object underneath.

use std::fmt;
use std::io::{self, Read, Write};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::net::{self, Shutdown};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use crate::options::socket_options;
use crate::sk::{self, BODY, BLOCKING_MS, KIND_DGRAM, KIND_STREAM};
use crate::{Domain, Protocol, SockAddr, Type};

fn handle_of(fd: RawFd) -> io::Result<u32> {
    std::os::fd::nonos_socket_handle(fd)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a socket descriptor"))
}

pub struct Socket {
    fd: OwnedFd,
    // std's NONOS sockets keep this per object, so a Socket carries its own
    // and hands it on when it becomes a std socket.
    nonblocking: AtomicBool,
    // A UDP socket: its reads go through std's UdpSocket, which takes off
    // the sender the service puts before each datagram. Known from new() or
    // from the std socket it was made from; a bare descriptor is taken for
    // a stream, as accept and every other way to one gives.
    datagram: bool,
    // Read and write timeouts in ms, 0 for none. std keeps these in its
    // socket objects, not the descriptor, so the std socket each call borrows
    // is handed them as nonblocking is; set on that borrowed object alone,
    // they were lost when it went, and a read never timed out.
    read_ms: AtomicU64,
    write_ms: AtomicU64,
}

impl Socket {
    pub fn new(domain: Domain, ty: Type, protocol: Option<Protocol>) -> io::Result<Socket> {
        if domain != Domain::IPV4 {
            return crate::unsupported("the NONOS network stack is IPv4 only");
        }
        let kind = match (ty, protocol) {
            (Type::STREAM, None | Some(Protocol::TCP)) => KIND_STREAM,
            (Type::DGRAM, None | Some(Protocol::UDP)) => KIND_DGRAM,
            _ => return crate::unsupported("net.sockets offers TCP streams and UDP datagrams only"),
        };
        let handle = sk::open(kind)?;
        let fd = std::os::fd::nonos_register_socket(handle)?;
        // SAFETY: the table just installed `fd` for this handle and nothing else owns it.
        let mut socket = unsafe { Socket::from_raw_fd(fd) };
        socket.datagram = kind == KIND_DGRAM;
        Ok(socket)
    }

    pub fn new_raw(domain: Domain, ty: Type, protocol: Option<Protocol>) -> io::Result<Socket> {
        Socket::new(domain, ty, protocol)
    }

    /// Port 0 is a free port from the dynamic range, as std's NONOS sockets
    /// and a Unix kernel give it: net.sockets binds only the port it is told
    /// and refuses 0, so a bind to an ephemeral port was AddrNotAvailable.
    pub fn bind(&self, address: &SockAddr) -> io::Result<()> {
        let addr = address.as_socket().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no address"))?;
        let handle = handle_of(self.as_raw_fd())?;
        let mut last = None;
        for port in ports(addr.port()) {
            let mut at = addr;
            at.set_port(port);
            match sk::quick(sk::OP_BIND, &sk::endpoint(handle, at)?, 0) {
                Ok(_) => return Ok(()),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| io::Error::new(io::ErrorKind::AddrInUse, "no free port")))
    }

    pub fn listen(&self, _backlog: i32) -> io::Result<()> {
        let handle = handle_of(self.as_raw_fd())?;
        sk::quick(sk::OP_LISTEN, &handle.to_le_bytes(), 0).map(drop)
    }

    /// Nonblocking, the connect is started and this returns at once; the
    /// socket turns writable when it completes (OP_POLL, as mio waits).
    pub fn connect(&self, address: &SockAddr) -> io::Result<()> {
        let addr = address.as_socket().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no address"))?;
        let body = sk::endpoint(handle_of(self.as_raw_fd())?, addr)?;
        if self.nonblocking.load(Relaxed) {
            sk::quick(sk::OP_CONNECT_NB, &body, 0).map(drop)
        } else {
            sk::call(sk::OP_CONNECT, &body, 0, BLOCKING_MS).map(drop)
        }
    }

    pub fn connect_timeout(&self, address: &SockAddr, timeout: Duration) -> io::Result<()> {
        let addr = address.as_socket().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no address"))?;
        let body = sk::endpoint(handle_of(self.as_raw_fd())?, addr)?;
        let ms = timeout.as_millis().clamp(1, u64::MAX as u128) as u64;
        sk::call(sk::OP_CONNECT, &body, 0, ms).map(drop)
    }

    /// The peer's address is not reported by net.sockets, so it comes back
    /// empty (`as_socket()` is `None`).
    /// net.sockets answers an accept with no connection waiting at once
    /// (status 6, or 17 once the service names it), so a blocking accept waits
    /// and asks again and a nonblocking one answers WouldBlock.
    pub fn accept(&self) -> io::Result<(Socket, SockAddr)> {
        let handle = handle_of(self.as_raw_fd())?;
        let mut nap = 1u64;
        let rx = loop {
            match sk::call_status(sk::OP_ACCEPT, &handle.to_le_bytes(), 8, BLOCKING_MS)? {
                Ok(rx) => break rx,
                Err(6 | 17) if self.nonblocking.load(Relaxed) => {
                    return Err(io::Error::new(io::ErrorKind::WouldBlock, "no connection waiting"));
                }
                Err(6 | 17) => {
                    std::thread::sleep(Duration::from_millis(nap));
                    nap = (nap * 2).min(10);
                }
                Err(code) => return Err(sk::error(code)),
            }
        };
        let fd = std::os::fd::nonos_register_socket(sk::u32_at(&rx, BODY))?;
        // SAFETY: the table just installed `fd` for the accepted handle.
        Ok((unsafe { Socket::from_raw_fd(fd) }, SockAddr::unknown()))
    }

    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.nonblocking.store(nonblocking, Relaxed);
        Ok(())
    }

    pub fn nonblocking(&self) -> io::Result<bool> {
        Ok(self.nonblocking.load(Relaxed))
    }

    pub fn try_clone(&self) -> io::Result<Socket> {
        let fd = self.fd.try_clone()?;
        let copy = Socket::owning(fd, self.datagram);
        copy.nonblocking.store(self.nonblocking.load(Relaxed), Relaxed);
        copy.read_ms.store(self.read_ms.load(Relaxed), Relaxed);
        copy.write_ms.store(self.write_ms.load(Relaxed), Relaxed);
        Ok(copy)
    }

    // A std stream over this descriptor that is never dropped as one, for the
    // operations std already implements on NONOS.
    fn stream(&self) -> ManuallyDrop<net::TcpStream> {
        // SAFETY: borrowed only for the call; ManuallyDrop keeps it from closing the fd.
        let s = ManuallyDrop::new(unsafe { net::TcpStream::from_raw_fd(self.fd.as_raw_fd()) });
        let _ = s.set_nonblocking(self.nonblocking.load(Relaxed));
        let _ = s.set_read_timeout(ms_to_dur(self.read_ms.load(Relaxed)));
        let _ = s.set_write_timeout(ms_to_dur(self.write_ms.load(Relaxed)));
        s
    }

    fn datagram(&self) -> ManuallyDrop<net::UdpSocket> {
        // SAFETY: as `stream`.
        let s = ManuallyDrop::new(unsafe { net::UdpSocket::from_raw_fd(self.fd.as_raw_fd()) });
        let _ = s.set_nonblocking(self.nonblocking.load(Relaxed));
        let _ = s.set_read_timeout(ms_to_dur(self.read_ms.load(Relaxed)));
        let _ = s.set_write_timeout(ms_to_dur(self.write_ms.load(Relaxed)));
        s
    }

    /// The socket's type, as it was made: STREAM or DGRAM.
    pub fn r#type(&self) -> io::Result<Type> {
        Ok(if self.datagram { Type::DGRAM } else { Type::STREAM })
    }

    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        if self.datagram {
            return self.datagram().send(buf);
        }
        (&*self.stream()).write(buf)
    }

    /// Bytes into `buf`: the next datagram, cut to the buffer, or what the
    /// stream has. Not upstream's name; `recv` is, and both read alike.
    pub fn recv_into(&self, buf: &mut [u8]) -> io::Result<usize> {
        if self.datagram {
            return self.datagram().recv(buf);
        }
        (&*self.stream()).read(buf)
    }

    /// As upstream: into memory that need not be initialised.
    pub fn recv(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<usize> {
        self.recv_into(init(buf))
    }

    /// The next datagram and who sent it. On a stream the sender is the
    /// peer, which net.sockets does not report: it comes back empty.
    pub fn recv_from(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<(usize, SockAddr)> {
        let buf = init(buf);
        if self.datagram {
            let (n, from) = self.datagram().recv_from(buf)?;
            return Ok((n, SockAddr::from(from)));
        }
        Ok(((&*self.stream()).read(buf)?, SockAddr::unknown()))
    }

    /// As std's sockets on NONOS: the service has no peek, so Unsupported.
    pub fn peek(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<usize> {
        if self.datagram {
            return self.datagram().peek(init(buf));
        }
        self.stream().peek(init(buf))
    }

    pub fn peek_from(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<(usize, SockAddr)> {
        if self.datagram {
            let (n, from) = self.datagram().peek_from(init(buf))?;
            return Ok((n, SockAddr::from(from)));
        }
        crate::unsupported("peek_from on a stream")
    }

    pub fn send_to(&self, buf: &[u8], addr: &SockAddr) -> io::Result<usize> {
        let to = addr.as_socket().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no address"))?;
        self.datagram().send_to(buf, to)
    }

    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.stream().shutdown(how)
    }

    pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.read_ms.store(dur_to_ms(dur)?, Relaxed);
        Ok(())
    }

    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(ms_to_dur(self.read_ms.load(Relaxed)))
    }

    pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.write_ms.store(dur_to_ms(dur)?, Relaxed);
        Ok(())
    }

    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(ms_to_dur(self.write_ms.load(Relaxed)))
    }

    fn owning(fd: OwnedFd, datagram: bool) -> Socket {
        Socket {
            fd,
            nonblocking: AtomicBool::new(false),
            datagram,
            read_ms: AtomicU64::new(0),
            write_ms: AtomicU64::new(0),
        }
    }

    socket_options!();
}

/// The dynamic port range (RFC 6335), and how many of it a bind to port 0
/// tries: as std's NONOS sockets do (transport/ephemeral.rs).
const DYNAMIC_FIRST: u32 = 49152;
const DYNAMIC_COUNT: u32 = 65536 - DYNAMIC_FIRST;
const TRIES: u32 = 64;

/// `port` itself, or for 0, TRIES ports of the dynamic range from a random
/// one, wrapping round its end. The start comes from std's RandomState,
/// which NONOS seeds from the kernel's CSPRNG.
fn ports(port: u16) -> impl Iterator<Item = u16> {
    use std::hash::BuildHasher;
    let (start, tries) = if port == 0 {
        let r = std::collections::hash_map::RandomState::new().hash_one(0u8);
        ((r % DYNAMIC_COUNT as u64) as u32, TRIES)
    } else {
        (0, 1)
    };
    (0..tries).map(move |i| if port == 0 { (DYNAMIC_FIRST + (start + i) % DYNAMIC_COUNT) as u16 } else { port })
}

/// A timeout in whole ms, at least 1, as std's NONOS sockets keep it; zero
/// is InvalidInput, as std says.
fn dur_to_ms(dur: Option<Duration>) -> io::Result<u64> {
    match dur {
        None => Ok(0),
        Some(d) if d.is_zero() => Err(io::Error::new(io::ErrorKind::InvalidInput, "zero timeout")),
        Some(d) => Ok(d.as_millis().clamp(1, u64::MAX as u128) as u64),
    }
}

fn ms_to_dur(ms: u64) -> Option<Duration> {
    (ms != 0).then(|| Duration::from_millis(ms))
}

/// `buf` zeroed and seen as initialised bytes: the reads underneath take
/// `&mut [u8]`, and zeroing first makes that view sound.
fn init(buf: &mut [MaybeUninit<u8>]) -> &mut [u8] {
    for b in buf.iter_mut() {
        b.write(0);
    }
    // SAFETY: every element was just written, so all `buf.len()` bytes are
    // initialised; MaybeUninit<u8> has u8's layout.
    unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), buf.len()) }
}

impl Read for Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.recv_into(buf)
    }
}

impl Read for &Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.recv_into(buf)
    }
}

impl Write for Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.send(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for &Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.send(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl fmt::Debug for Socket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Socket").field("fd", &self.fd.as_raw_fd()).finish()
    }
}

impl AsRawFd for Socket {
    fn as_raw_fd(&self) -> RawFd {
        self.fd.as_raw_fd()
    }
}

impl IntoRawFd for Socket {
    fn into_raw_fd(self) -> RawFd {
        self.fd.into_raw_fd()
    }
}

impl FromRawFd for Socket {
    unsafe fn from_raw_fd(fd: RawFd) -> Socket {
        // SAFETY: forwarded to the caller's obligation that `fd` is open and owned.
        Socket::owning(unsafe { OwnedFd::from_raw_fd(fd) }, false)
    }
}

impl AsFd for Socket {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

impl From<OwnedFd> for Socket {
    fn from(fd: OwnedFd) -> Socket {
        Socket::owning(fd, false)
    }
}

impl From<Socket> for OwnedFd {
    fn from(socket: Socket) -> OwnedFd {
        socket.fd
    }
}

macro_rules! std_conversions {
    ($($ty:ty => $datagram:expr),*) => {$(
        impl From<Socket> for $ty {
            fn from(socket: Socket) -> $ty {
                let nonblocking = socket.nonblocking.load(Relaxed);
                let (read, write) = (socket.read_ms.load(Relaxed), socket.write_ms.load(Relaxed));
                // SAFETY: the Socket gives up its descriptor to the std socket.
                let s = unsafe { <$ty>::from_raw_fd(socket.into_raw_fd()) };
                let _ = s.set_nonblocking(nonblocking);
                apply_timeouts(&s, read, write);
                s
            }
        }
        impl From<$ty> for Socket {
            fn from(s: $ty) -> Socket {
                // SAFETY: the std socket gives up its descriptor.
                let mut socket = unsafe { Socket::from_raw_fd(s.into_raw_fd()) };
                socket.datagram = $datagram;
                socket
            }
        }
    )*};
}

/// A Socket's timeouts, handed on to the std socket it becomes.
trait Timeouts {
    fn apply(&self, read: Option<Duration>, write: Option<Duration>);
}

impl Timeouts for net::TcpStream {
    fn apply(&self, read: Option<Duration>, write: Option<Duration>) {
        let _ = self.set_read_timeout(read);
        let _ = self.set_write_timeout(write);
    }
}

impl Timeouts for net::UdpSocket {
    fn apply(&self, read: Option<Duration>, write: Option<Duration>) {
        let _ = self.set_read_timeout(read);
        let _ = self.set_write_timeout(write);
    }
}

/// A listener has no timeouts; it accepts or answers WouldBlock.
impl Timeouts for net::TcpListener {
    fn apply(&self, _read: Option<Duration>, _write: Option<Duration>) {}
}

fn apply_timeouts<T: Timeouts>(s: &T, read: u64, write: u64) {
    s.apply(ms_to_dur(read), ms_to_dur(write));
}

std_conversions!(net::TcpStream => false, net::TcpListener => false, net::UdpSocket => true);

/// A borrowed socket, for the option calls on another socket type. It cannot
/// keep a nonblocking flag, so that one belongs to the owning socket.
pub struct SockRef<'a> {
    fd: BorrowedFd<'a>,
}

impl SockRef<'_> {
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        crate::unsupported("set nonblocking on the owning socket, not a SockRef")
    }

    pub fn as_raw_fd(&self) -> RawFd {
        self.fd.as_raw_fd()
    }

    socket_options!();
}

impl<'a, T: AsFd> From<&'a T> for SockRef<'a> {
    fn from(value: &'a T) -> SockRef<'a> {
        SockRef { fd: value.as_fd() }
    }
}

impl fmt::Debug for SockRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SockRef").field("fd", &self.fd.as_raw_fd()).finish()
    }
}
