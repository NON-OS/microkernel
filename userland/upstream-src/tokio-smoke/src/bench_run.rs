// One run of the readiness bench (bench.rs): open N sockets, check the
// echo answers each, then time the round trips.

use std::time::Instant;

use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};

use crate::bench::{BENCH_ECHO, BENCH_ROUNDS};

pub async fn run(n: usize, rep: usize) -> bool {
    let mut socks = Vec::with_capacity(n);
    for _ in 0..n {
        let s = match UdpSocket::bind("0.0.0.0:0").await {
            Ok(s) => s,
            Err(e) => {
                println!("[TOKIO-BENCH] n={} bind failed: {}", n, e);
                return false;
            }
        };
        if let Err(e) = s.connect(BENCH_ECHO).await {
            println!("[TOKIO-BENCH] n={} connect failed: {}", n, e);
            return false;
        }
        socks.push(s);
    }
    let payload = [0x5Au8; 32];
    let mut buf = [0u8; 64];
    // Is anyone echoing? One try per socket, so each starts answered.
    for s in &socks {
        let echoed = s.send(&payload).await.is_ok()
            && matches!(timeout(Duration::from_secs(3), s.recv(&mut buf)).await, Ok(Ok(_)));
        if !echoed {
            println!("[TOKIO-BENCH] skipped: no echo at {}", BENCH_ECHO);
            return false;
        }
    }
    let mut ms = Vec::with_capacity(BENCH_ROUNDS);
    let mut lost = 0usize;
    let start = Instant::now();
    for round in 0..BENCH_ROUNDS {
        let s = &socks[round % n];
        let t0 = Instant::now();
        if s.send(&payload).await.is_err() {
            lost += 1;
            continue;
        }
        match timeout(Duration::from_secs(1), s.recv(&mut buf)).await {
            Ok(Ok(_)) => ms.push(t0.elapsed().as_millis() as u64),
            _ => lost += 1,
        }
    }
    let total = start.elapsed();
    ms.sort_unstable();
    let at = |q: usize| ms.get((ms.len().saturating_sub(1)) * q / 100).copied().unwrap_or(0);
    let done = ms.len().max(1) as u128;
    println!(
        "[TOKIO-BENCH] n={} run={} rounds={} lost={} mean_us={} p50_ms={} p99_ms={} max_ms={} total_ms={}",
        n,
        rep,
        BENCH_ROUNDS,
        lost,
        total.as_micros() / done,
        at(50),
        at(99),
        ms.last().copied().unwrap_or(0),
        total.as_millis()
    );
    true
}
