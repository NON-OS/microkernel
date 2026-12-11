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

//! ORDER_STATUS (handlers/orders.rs): the body is exactly an orderId, and the
//! job runs over the kept order with that id.

use nonos_nox_meter::flow::Work as Job;
use nonos_nox_meter::orders::Order;
use nonos_payment_proto::{job_id, EINVAL, ENOENT, OP_ORDER_STATUS};

use crate::fixtures::{rig, run, SENDER};
use crate::handlers::orders::order_status;

fn order(id: u8) -> Order {
    Order {
        chain_id: 1,
        order_id: [id; 32],
        deposit: [0x0d; 20],
        terms: [[id; 32]; 14],
        refund_to: [0x09; 20],
        refund_salt: [0x0a; 32],
        refund_taken: false,
        plain: false,
    }
}

#[test]
fn a_body_that_is_not_one_order_id_is_einval() {
    for len in [0, 31, 33] {
        let mut r = rig(None, vec![]);
        r.orders = vec![order(1)];
        let (status, rest, jobs) = run(r, OP_ORDER_STATUS, &vec![1; len], order_status);
        assert_eq!((status, rest.len(), jobs.len()), (EINVAL, 0, 0), "{len} bytes");
    }
}

#[test]
fn an_unknown_order_is_enoent() {
    let mut r = rig(None, vec![]);
    r.orders = vec![order(1)];
    let (status, _, jobs) = run(r, OP_ORDER_STATUS, &[2; 32], order_status);
    assert_eq!((status, jobs.len()), (ENOENT, 0));
}

#[test]
fn a_kept_order_starts_its_status_job() {
    let mut r = rig(None, vec![]);
    r.orders = vec![order(1), order(2)];
    let (status, rest, mut jobs) = run(r, OP_ORDER_STATUS, &[2; 32], order_status);
    assert_eq!((status, rest.as_slice(), jobs.len()), (0, &job_id(1)[..], 1));
    let (pid, job) = jobs.remove(0);
    let Job::OrderStatus(o) = job else { panic!("ORDER_STATUS starts an OrderStatus job") };
    assert_eq!((pid, o), (SENDER, order(2)));
}
