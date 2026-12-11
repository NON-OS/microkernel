// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! ORDER_NEW (handlers/orders.rs): the body is parsed, a kept offer must match
//! it, the chain must have NOX, the escrow and a pinned forwarder initcode
//! hash, and only then is the order salt drawn and the order planned. A chain
//! without the pinned hash is refused with ENOENT before any draw; without
//! the devnet feature no chain has one, and with it only chain 31337 does.

use nonos_nox_config::{forwarder_initcode_hash, MAINNET, SEPOLIA};
use nonos_payment_proto::{EINVAL, ENOENT, OP_ORDER_NEW};

use crate::fixtures::{kept, request, rig, run, NOW_S};
use crate::handlers::orders::order_new;
use crate::stand_ins::with;

/// The local test chain id, named here because nonos_nox_config names it
/// only with devnet on.
const LOCAL: u64 = 31_337;

#[test]
fn a_short_body_is_einval_before_the_offers_are_read() {
    let body = request(LOCAL).encode();
    let (status, rest, jobs) =
        run(rig(Some(0x5a), vec![]), OP_ORDER_NEW, &body[..body.len() - 1], order_new);
    assert_eq!((status, rest.len(), jobs.len()), (EINVAL, 0, 0));
    with(|r| assert!(r.offers_at.is_empty() && r.draws == 0));
}

#[test]
fn no_kept_offer_is_enoent_and_draws_nothing() {
    let (status, rest, jobs) =
        run(rig(Some(0x5a), vec![]), OP_ORDER_NEW, &request(LOCAL).encode(), order_new);
    assert_eq!((status, rest.len(), jobs.len()), (ENOENT, 0, 0));
    // The offers are read at the clock in whole seconds.
    with(|r| assert_eq!((r.offers_at.as_slice(), r.draws), (&[NOW_S][..], 0)));
}

#[test]
fn a_kept_offer_for_another_release_is_enoent() {
    let n = request(LOCAL);
    let mut other = kept(&n);
    other.release_key = [0xee; 32];
    let (status, _, jobs) = run(rig(Some(0x5a), vec![other]), OP_ORDER_NEW, &n.encode(), order_new);
    assert_eq!((status, jobs.len()), (ENOENT, 0));
    with(|r| assert_eq!(r.draws, 0));
}

/// Every chain the config knows, and the local one.
fn chains() -> [u64; 3] {
    [MAINNET, SEPOLIA, LOCAL]
}

#[test]
fn a_chain_without_a_pinned_forwarder_hash_is_refused_before_any_draw() {
    let unpinned = chains().into_iter().filter(|c| forwarder_initcode_hash(*c).is_none());
    let mut seen = 0;
    for chain in unpinned {
        let n = request(chain);
        let (status, rest, jobs) =
            run(rig(Some(0x5a), vec![kept(&n)]), OP_ORDER_NEW, &n.encode(), order_new);
        assert_eq!((status, rest.len(), jobs.len()), (ENOENT, 0, 0), "chain {chain}");
        with(|r| assert_eq!(r.draws, 0, "chain {chain}: no salt is drawn"));
        seen += 1;
    }
    // Mainnet and Sepolia are never pinned; the local chain only with devnet.
    let expected = if cfg!(feature = "devnet") { 2 } else { 3 };
    assert_eq!(seen, expected);
}

#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_build_pins_no_forwarder_hash() {
    assert!(chains().into_iter().all(|c| forwarder_initcode_hash(c).is_none()));
}

#[cfg(feature = "devnet")]
mod pinned {
    use nonos_marketplace_abi::Keccak;
    use nonos_nox_chunks::{deposit_address, refund_commit};
    use nonos_nox_config::{address, forwarder_initcode_hash, Contract, ORDER_TAG};
    use nonos_nox_meter::flow::Work as Job;
    use nonos_nox_meter::orders::{order_takes, Order};
    use nonos_payment_proto::{job_id, OrderNew, EAGAIN, EPROTO, ETIME, OP_ORDER_NEW};

    use super::LOCAL;
    use crate::fixtures::{kept, request, rig, run, SENDER};
    use crate::handlers::orders::order_new;
    use crate::keccak::Host;
    use crate::stand_ins::with;

    /// The order ORDER_NEW started for `n` with a kept offer and draws of `fill`.
    fn made(n: &OrderNew, fill: u8) -> Order {
        let (status, rest, mut jobs) =
            run(rig(Some(fill), vec![kept(n)]), OP_ORDER_NEW, &n.encode(), order_new);
        assert_eq!((status, rest.as_slice()), (0, &job_id(1)[..]), "the first job id");
        assert_eq!(jobs.len(), 1);
        let (pid, job) = jobs.remove(0);
        assert_eq!(pid, SENDER);
        let Job::OrderNew(o) = job else { panic!("ORDER_NEW starts an OrderNew job") };
        o
    }

    fn word(tail: &[u8]) -> [u8; 32] {
        let mut w = [0u8; 32];
        w[32 - tail.len()..].copy_from_slice(tail);
        w
    }

    #[test]
    fn the_local_chain_is_pinned() {
        assert!(forwarder_initcode_hash(LOCAL).is_some());
    }

    #[test]
    fn a_pinned_chain_builds_the_order() {
        let n = request(LOCAL);
        let o = made(&n, 0x5a);
        with(|r| assert_eq!(r.draws, 1, "one salt per order"));
        let nox = address(LOCAL, Contract::NoxToken).expect("NOX on the local chain");
        let escrow = address(LOCAL, Contract::Escrow).expect("the escrow on the local chain");
        let fwd = forwarder_initcode_hash(LOCAL).expect("the pinned hash");

        assert_eq!(o.chain_id, LOCAL);
        assert_eq!((o.refund_to, o.refund_salt), (n.refund_to, n.refund_salt));
        assert!(!o.refund_taken && !o.plain);
        assert!(order_takes(&o, &kept(&n)), "the order commits to the kept offer");
        assert_eq!(o.terms[3], word(&n.payee));
        assert_eq!(o.terms[4], word(&nox), "paid in the config NOX");
        assert_eq!(o.terms[5], word(&n.amount.to_be_bytes()));
        assert_eq!(o.terms[6], word(&n.deadline.to_be_bytes()));
        assert_eq!(o.terms[12], refund_commit(&Host, &n.refund_to, &n.refund_salt));
        assert_eq!(o.terms[13], [0x5a; 32], "the drawn salt, not the refund salt");

        // orderId = keccak256(abi.encode(ORDER_TAG, chainId, escrow, terms)).
        let mut pre = Vec::new();
        pre.extend_from_slice(&ORDER_TAG);
        pre.extend_from_slice(&word(&LOCAL.to_be_bytes()));
        pre.extend_from_slice(&word(&escrow));
        o.terms.iter().for_each(|t| pre.extend_from_slice(t));
        assert_eq!(o.order_id, Host.keccak256(&pre));
        assert_eq!(o.deposit, deposit_address(&Host, &escrow, &o.order_id, &fwd));
    }

    #[test]
    fn each_draw_is_a_different_order_and_deposit() {
        let n = request(LOCAL);
        let (a, b) = (made(&n, 0x5a), made(&n, 0xa5));
        assert_ne!(a.order_id, b.order_id);
        assert_ne!(a.deposit, b.deposit);
    }

    #[test]
    fn a_failed_draw_starts_nothing() {
        let n = request(LOCAL);
        let (status, rest, jobs) =
            run(rig(None, vec![kept(&n)]), OP_ORDER_NEW, &n.encode(), order_new);
        assert_eq!((status, rest.len(), jobs.len()), (EAGAIN, 0, 0));
        with(|r| assert_eq!(r.draws, 1));
    }

    #[test]
    fn a_deadline_inside_the_minimum_lead_is_etime() {
        let mut n = request(LOCAL);
        n.deadline = crate::fixtures::NOW_S + 3_600;
        let (status, _, jobs) =
            run(rig(Some(0x5a), vec![kept(&n)]), OP_ORDER_NEW, &n.encode(), order_new);
        assert_eq!((status, jobs.len()), (ETIME, 0));
    }

    #[test]
    fn a_zero_refund_salt_is_eproto() {
        let mut n = request(LOCAL);
        n.refund_salt = [0; 32];
        let (status, _, jobs) =
            run(rig(Some(0x5a), vec![kept(&n)]), OP_ORDER_NEW, &n.encode(), order_new);
        assert_eq!((status, jobs.len()), (EPROTO, 0));
    }
}
