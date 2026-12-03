// The readiness bench. N UDP sockets are open and registered with the
// reactor; one round trip at a time goes out on each in turn to the echo
// and back, so every wake has N-1 idle registrations beside it, and the
// time per round trip is the reactor's cost of finding the one that rose.
// The clock is in milliseconds, so the mean comes from the whole run's
// time over its rounds, and the percentiles are whole milliseconds.

use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};

// The readiness bench's echo: a UDP echo on the host gateway, port 9001.
// With none answering, the bench says so and is skipped.
pub const BENCH_ECHO: &str = "10.0.2.2:9001";
// Sockets held open at once (net.sockets can hold eight UDP ports through
// net.core today) and round trips per run.
pub const BENCH_SOCKETS: [usize; 3] = [1, 4, 8];
pub const BENCH_ROUNDS: usize = 400;
// Each size is run this many times, so the spread between runs is seen.
pub const BENCH_REPEATS: usize = 3;
// How long the idle phase waits with every socket registered and nothing
// arriving: what the reactor costs while there is nothing to do.
pub const BENCH_IDLE_SECS: u64 = 10;

pub async fn all() {
    for rep in 0..BENCH_REPEATS {
        for n in BENCH_SOCKETS {
            if !crate::bench_run::run(n, rep).await {
                return;
            }
        }
    }
    idle().await;
}

// The idle phase: eight sockets registered and nothing arriving for ten
// seconds. Its two lines bracket the window, so a host can read what the
// machine spent in it (a reactor that polls keeps a processor busy; one
// that waits for the push leaves it idle).
async fn idle() {
    let mut socks = Vec::with_capacity(8);
    for _ in 0..8 {
        let Ok(s) = UdpSocket::bind("0.0.0.0:0").await else { return };
        socks.push(s);
    }
    println!("[TOKIO-BENCH] idle begin n={} secs={}", socks.len(), BENCH_IDLE_SECS);
    let mut buf = [0u8; 64];
    let _ = timeout(Duration::from_secs(BENCH_IDLE_SECS), socks[0].recv(&mut buf)).await;
    println!("[TOKIO-BENCH] idle end");
}
