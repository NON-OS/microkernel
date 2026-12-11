//! Exercise the settlement read path with recorded RPC requests on both hosts.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/call.rs"]
mod call;
#[path = "../../capsule_wallet_nonos/src/wallet/act/review_gate.rs"]
pub mod review_gate;
pub mod mounts_market {
    pub use crate::review_gate;
}
#[path = "../src/review_gate_fixture.rs"]
pub mod fixture;
mod keccak {
    pub use super::fixture::kec as keccak;
}
#[path = "../../capsule_nox_settle/src/chain/read_pins.rs"]
mod read_pins;

#[path = "settle_read_batch/net.rs"]
mod net;

use nonos_nox_config::{address, Contract};
use nonos_settle_proto::{ENOENT, EPROTO};

#[test]
fn an_unknown_address_or_an_unread_pin_never_reaches_either_host() {
    let chain = 11_155_111;
    let unread = address(chain, Contract::NoxToken).unwrap();
    let mut rpc = net::Rpc::default();
    for at in [unread, [42; 20]] {
        for second in [false, true] {
            assert_eq!(call::eth_calls_at(&mut rpc, chain, &[(at, vec![7])], second), Err(ENOENT));
        }
    }
    assert!(rpc.requests.is_empty());
}

#[test]
fn a_view_answer_without_the_proxy_evidence_is_never_returned() {
    let at = address(1, Contract::NoxToken).unwrap();
    let mut rpc = net::Rpc {
        reply: br#"[{"jsonrpc":"2.0","id":1,"result":"0x01"}]"#.to_vec(),
        ..Default::default()
    };
    for second in [false, true] {
        assert_eq!(call::eth_calls_at(&mut rpc, 1, &[(at, vec![7])], second), Err(EPROTO));
        let (host, body) = rpc.requests.last().unwrap();
        assert_eq!(*host, second);
        let wire = core::str::from_utf8(body).unwrap();
        assert!(wire.contains("eth_getCode") && wire.contains("eth_getStorageAt"));
        assert!(wire.contains("0x9d7b52c2"));
    }
}

#[test]
fn matching_proxy_evidence_releases_two_results_in_call_order() {
    use fixture::{final_like, hex, slot_of};
    use nonos_nox_config::{NOX_FINAL_IMPLEMENTATION, NOX_FINAL_VERSION};
    let chain = 1;
    let at = address(chain, Contract::NoxToken).unwrap();
    let code = hex(&final_like(&NOX_FINAL_IMPLEMENTATION));
    let slot = hex(&slot_of(&NOX_FINAL_IMPLEMENTATION));
    let mut version = [0; 96];
    version[31] = 32;
    version[63] = NOX_FINAL_VERSION.len() as u8;
    version[64..64 + NOX_FINAL_VERSION.len()].copy_from_slice(NOX_FINAL_VERSION.as_bytes());
    let returns = [(5, hex(&version)), (2, hex(&[8])), (3, code), (1, hex(&[7])), (4, slot)];
    let replies: Vec<_> = returns
        .iter()
        .map(|(id, data)| format!(r#"{{"jsonrpc":"2.0","id":{id},"result":"{data}"}}"#))
        .collect();
    let mut rpc =
        net::Rpc { reply: format!("[{}]", replies.join(",")).into_bytes(), ..Default::default() };
    assert_eq!(
        call::eth_calls(&mut rpc, chain, &[(at, vec![1]), (at, vec![2])]),
        Ok(vec![vec![7], vec![8]])
    );
    assert_eq!(rpc.requests.len(), 1);
    let body = core::str::from_utf8(&rpc.requests[0].1).unwrap();
    assert_eq!(body.matches("eth_getCode").count(), 1);
    assert_eq!(body.matches("eth_getStorageAt").count(), 1);
    for index in [0, 2, 4] {
        let mut wrong = replies.clone();
        let id = returns[index].0;
        wrong[index] = format!(r#"{{"jsonrpc":"2.0","id":{id},"result":"0x01"}}"#);
        rpc.reply = format!("[{}]", wrong.join(",")).into_bytes();
        assert_eq!(call::eth_calls(&mut rpc, chain, &[(at, vec![1]), (at, vec![2])]), Err(EPROTO));
    }
}

#[cfg(feature = "dev-chain")]
#[test]
fn two_runtime_targets_each_require_their_own_code_reply() {
    let a = address(31337, Contract::Settlement).unwrap();
    let b = address(31337, Contract::Escrow).unwrap();
    let mut rpc = net::Rpc {
        reply: br#"[{"id":1,"result":"0x01"},{"id":2,"result":"0x02"},{"id":3,"result":"0x"}]"#
            .to_vec(),
        ..Default::default()
    };
    assert_eq!(call::eth_calls(&mut rpc, 31337, &[(a, vec![1]), (b, vec![2])]), Err(EPROTO));
    let body = core::str::from_utf8(&rpc.requests[0].1).unwrap();
    assert_eq!(body.matches("eth_getCode").count(), 2);
    assert!(!body.contains("eth_getStorageAt"));
}
