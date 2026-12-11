//! Every read a NOX swap makes, against the live mainnet token at the latest
//! block. Runs only when NOX_FORK_RPC names a mainnet RPC endpoint, as the
//! nox/vyper fork tests do; it asks that endpoint directly with the `curl`
//! binary, not over Tor. A call that reverts or fails, on any route through
//! NOX, fails it.

use std::io::Write;
use std::process::{Command, Stdio};

use super::super::route::route;
use super::super::{parse, MAINNET};
use super::calls;
use crate::evm::network::Network;
use crate::evm::reply::{batch, Answer};
use crate::evm::rpc::Call;
use crate::net::asset::Coin;

/// An account with no NOX state of its own.
const FROM: [u8; 20] = [0x11; 20];

fn endpoint() -> Option<String> {
    std::env::var("NOX_FORK_RPC").ok().filter(|u| !u.is_empty())
}

/* `calls` as one batch, ids 0 up, and their answers in order. */
fn ask(url: &str, calls: &[Call]) -> Vec<Answer> {
    let items: Vec<String> = calls
        .iter()
        .enumerate()
        .map(|(id, c)| {
            format!(
                r#"{{"jsonrpc":"2.0","id":{id},"method":"{}","params":{}}}"#,
                c.method, c.params
            )
        })
        .collect();
    let body = format!("[{}]", items.join(","));
    let mut child = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--max-time", "60"])
        .args(["-H", "Content-Type: application/json", "--data-binary", "@-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("curl");
    child.stdin.take().expect("stdin").write_all(body.as_bytes()).expect("the batch");
    let out = child.wait_with_output().expect("curl ran");
    assert!(out.status.success(), "the RPC refused the batch");
    let text = String::from_utf8(out.stdout).expect("utf-8");
    batch(&text, calls.len()).unwrap_or_else(|e| panic!("{e:?}: {text}"))
}

#[test]
fn every_swap_read_of_the_final_token_answers_at_the_latest_block() {
    let Some(url) = endpoint() else {
        eprintln!("NOX_FORK_RPC not set: the swap fork test is skipped");
        return;
    };
    let chain = Network::Mainnet.chain();
    for (from, to) in [(Coin::Eth, Coin::Nox), (Coin::Nox, Coin::Eth), (Coin::Nox, Coin::Usdc)] {
        let hops = route(&chain, &MAINNET, from, to).expect("a route");
        let asked = calls(&chain, &MAINNET, &FROM, &hops, true);
        let answers = ask(&url, &asked);
        for (call, a) in asked.iter().zip(&answers) {
            assert!(
                matches!(a, Answer::Result(_)),
                "{from:?} to {to:?}: {} {} did not answer",
                call.method,
                call.params
            );
        }
        let market = parse::market(&chain, &hops, from != Coin::Eth, true, &answers)
            .expect("the answers' shape")
            .unwrap_or_else(|why| panic!("{from:?} to {to:?} refused: {why}"));
        let nox = market.nox.expect("NOX's state");
        let (threshold, chunk, _) = nox.fee_sale.expect("the fee sale");
        assert!(threshold > 0 && chunk > 0, "threshold {threshold}, chunk {chunk}");
        eprintln!("{from:?} to {to:?}: {} reads answered, {nox:?}", answers.len());
    }
}
