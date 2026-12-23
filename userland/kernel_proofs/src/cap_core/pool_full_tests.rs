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

//! The shared object pool run out (core::make, core::objects, core::sweep):
//! services that may each hold SERVICE_LIMIT objects fill every index. A
//! process that asks then is refused plainly (Full, ENOSPC) with nothing
//! written, the objects of the others keep working, and once one of them
//! ends its objects are swept and the process that was refused makes its
//! own. A process that fills every slot of its own table is refused as
//! plainly (Occupied, EBUSY; past the end BadHandle, EINVAL), and its
//! neighbour goes on making.

use super::core_rule::ipc::OBJ_INDEX_BITS;
use super::core_rule::life::{close, open, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::notice::{signal, wait};
use super::core_rule::quota::SERVICE_LIMIT;
use super::core_rule::{CapError, KIND_NOTIFICATION};

const IPC: u64 = 1 << CLASS_IPC;
const REGISTER_SERVICE: u64 = 1 << 10;
const LATE: u32 = 1;
const KEY: usize = 0xF000;

fn service(p: u32) -> u32 {
    10 + p
}

#[test]
fn a_process_finding_the_pool_full_is_refused_plainly_and_hurts_no_one() {
    let pool = 1usize << OBJ_INDEX_BITS;
    let services = (pool / SERVICE_LIMIT as usize) as u32;
    let mut h = Held::new(0, 0);
    for p in 0..services {
        open(
            &mut h,
            service(p),
            KEY + p as usize,
            IPC | REGISTER_SERVICE,
            SERVICE_LIMIT as usize + 1,
        );
        for s in 1..=SERVICE_LIMIT {
            make(&mut h, service(p), KEY + p as usize, KIND_NOTIFICATION, s).unwrap();
        }
    }
    open(&mut h, LATE, KEY - 1, IPC, 8);
    assert_eq!(make(&mut h, LATE, KEY - 1, KIND_NOTIFICATION, 1), Err(MakeError::Full));
    assert!(
        h.tables[LATE as usize].slots.iter().all(Option::is_none),
        "a refused make writes nothing"
    );
    assert_eq!(h.quota.of(LATE), 0, "and charges nothing");
    let first = service(0);
    signal(&mut h, first, KEY, first, 7, 0b11).unwrap();
    assert_eq!(
        wait(&mut h, first, KEY, first, 7, false),
        Ok(0b11),
        "a full pool stops no one's objects"
    );
    close(&mut h, service(services - 1), KEY + services as usize - 1);
    make(&mut h, LATE, KEY - 1, KIND_NOTIFICATION, 1)
        .expect("the objects of an ended process are swept for the next");
    let bad = super::invariants::broken(&h);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn a_process_filling_its_own_table_is_refused_plainly_and_hurts_no_one() {
    const SLOTS: u32 = 8;
    let mut h = Held::new(0, 0);
    open(&mut h, LATE, KEY, IPC, SLOTS as usize);
    open(&mut h, 2, KEY + 1, IPC, SLOTS as usize);
    for s in 1..SLOTS {
        make(&mut h, LATE, KEY, KIND_NOTIFICATION, s).unwrap();
    }
    let made = h.quota.of(LATE);
    for s in 1..SLOTS {
        assert_eq!(
            make(&mut h, LATE, KEY, KIND_NOTIFICATION, s),
            Err(MakeError::Cap(CapError::Occupied))
        );
    }
    assert_eq!(
        make(&mut h, LATE, KEY, KIND_NOTIFICATION, SLOTS),
        Err(MakeError::Cap(CapError::BadHandle))
    );
    assert_eq!(h.quota.of(LATE), made, "a refused make charges nothing");
    make(&mut h, 2, KEY + 1, KIND_NOTIFICATION, 1).expect("the neighbour still makes");
    let bad = super::invariants::broken(&h);
    assert!(bad.is_empty(), "{bad:?}");
}
