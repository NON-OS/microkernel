// NONOS Operating System (AGPL-3.0-or-later)
//! The driver capsule on a thread of its own, in its shipped loop. net.core
//! hands it one request at a time and goes on only once the loop waits for
//! the next, so a run is the same every time.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use driver_host::{play, play_callers, Callers};

use crate::cable::Cable;
use crate::host::Host;
use crate::kinds::Kind;

/// The pid the requests of net.core come from.
const NET_CORE: u32 = 77;
/// Real time: a driver that loops for ever fails its proof, never hangs it.
const STUCK: Duration = Duration::from_secs(20);

enum Said {
    Reply(Vec<u8>),
    Waiting,
}

struct Ended;

/// One clock for both sides, that of net.core: bring this thread up to it.
pub fn follow_clock() {
    let behind = nonos_libc::mk_uptime_ms() - driver_host::mk_uptime_ms();
    driver_host::advance(u64::try_from(behind).expect("the clock went back"));
}

/// Have driver.xhci0 found from now on.
fn register(host: &mut Option<Host>) {
    if let Some(mut host) = host.take() {
        play(move |req| Some(host.answer(req)));
    }
}

struct NetCore {
    /// driver.xhci0, until it registers.
    host: Option<Host>,
    cable: Cable,
    asked: Receiver<Vec<u8>>,
    said: Sender<Said>,
}

impl Callers for NetCore {
    fn next(&mut self, _wait_ms: u64) -> Option<(u32, Vec<u8>)> {
        let _ = self.said.send(Said::Waiting);
        match self.asked.recv() {
            Ok(req) => {
                follow_clock();
                if !self.cable.look().no_host {
                    register(&mut self.host);
                }
                Some((NET_CORE, req))
            }
            Err(_) => resume_unwind(Box::new(Ended)),
        }
    }

    fn replied(&mut self, to: u32, reply: &[u8]) {
        assert_eq!(to, NET_CORE);
        let _ = self.said.send(Said::Reply(reply.to_vec()));
    }
}

pub struct Driver {
    ask: Option<Sender<Vec<u8>>>,
    said: Receiver<Said>,
    thread: Option<JoinHandle<()>>,
}

impl Driver {
    pub fn start(kind: &'static Kind, cable: Cable) -> Self {
        let ((ask, asked), (tell, said)) = (channel(), channel());
        let thread = std::thread::spawn(move || {
            let mut host = Some(Host::new(kind, cable.clone()));
            if !cable.look().no_host {
                register(&mut host);
            }
            play_callers(NetCore { host, cable, asked, said: tell });
            let end = catch_unwind(AssertUnwindSafe(|| (kind.run)()));
            if let Err(e) = end {
                if !e.is::<Ended>() {
                    resume_unwind(e);
                }
            }
        });
        let d = Self { ask: Some(ask), said, thread: Some(thread) };
        assert!(d.settled().is_none());
        d
    }

    /// The reply, if one came, once the driver waits for its next request.
    fn settled(&self) -> Option<Vec<u8>> {
        let mut reply = None;
        loop {
            match self.said.recv_timeout(STUCK).expect("the driver is stuck or died") {
                Said::Reply(r) => assert!(reply.replace(r).is_none(), "answered twice"),
                Said::Waiting => return reply,
            }
        }
    }

    pub fn call(&self, req: &[u8]) -> Vec<u8> {
        let ask = self.ask.as_ref().expect("the driver runs");
        ask.send(req.to_vec()).expect("the driver died");
        self.settled().expect("a request with no answer")
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.ask = None;
        let end = self.thread.take().map(JoinHandle::join);
        if !std::thread::panicking() {
            assert!(!matches!(end, Some(Err(_))), "the driver panicked");
        }
    }
}
