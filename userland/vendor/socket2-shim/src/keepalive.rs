// TCP keepalive parameters. The NONOS stack sends no keepalives, so a socket
// refuses them as Unsupported; the type exists so callers can describe them.

use std::time::Duration;

// The fields describe what was asked; the stack honours none of them.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TcpKeepalive {
    pub(crate) time: Option<Duration>,
    pub(crate) interval: Option<Duration>,
    pub(crate) retries: Option<u32>,
}

impl TcpKeepalive {
    pub const fn new() -> TcpKeepalive {
        TcpKeepalive { time: None, interval: None, retries: None }
    }
    pub const fn with_time(self, time: Duration) -> TcpKeepalive {
        TcpKeepalive { time: Some(time), ..self }
    }
    pub const fn with_interval(self, interval: Duration) -> TcpKeepalive {
        TcpKeepalive { interval: Some(interval), ..self }
    }
    pub const fn with_retries(self, retries: u32) -> TcpKeepalive {
        TcpKeepalive { retries: Some(retries), ..self }
    }
}

impl Default for TcpKeepalive {
    fn default() -> TcpKeepalive {
        TcpKeepalive::new()
    }
}
