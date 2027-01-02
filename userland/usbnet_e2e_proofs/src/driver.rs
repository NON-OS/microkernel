// NONOS Operating System (AGPL-3.0-or-later)
//! The driver capsule on a thread of its own, in its shipped loop. net.core
//! hands it one request at a time and goes on only once the loop waits for
//! the next, so a run is the same every time.

use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use driver_host::play_callers;

use crate::cable::Cable;
use crate::host::Host;
use crate::inbox::{register, Ended, NetCore, Said};
use crate::kinds::Kind;

/// Real time: a driver that loops for ever fails its proof, never hangs it.
const STUCK: Duration = Duration::from_secs(20);

pub struct Driver {
    ask: Option<Sender<Option<Vec<u8>>>>,
    said: Receiver<Said>,
    thread: Option<JoinHandle<()>>,
}

impl Driver {
    /// The driver of `kind` on a controller with `ports`.
    pub fn start(kind: &'static Kind, ports: Vec<(&'static Kind, Cable)>) -> Self {
        let ((ask, asked), (tell, said)) = (channel(), channel());
        let thread = std::thread::spawn(move || {
            let cable = ports[0].1.clone();
            let mut host = Some(Host::new(ports));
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
        ask.send(Some(req.to_vec())).expect("the driver died");
        self.settled().expect("a request with no answer")
    }

    /// The wait of the driver for a request, if it has an end, is over.
    pub fn idle(&self) {
        let ask = self.ask.as_ref().expect("the driver runs");
        ask.send(None).expect("the driver died");
        assert!(self.settled().is_none(), "an answer to nothing");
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
