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

//! A boot where everything held, and the pieces a test changes in it. The
//! host double of the window (apps_proofs) shows this boot too, so it names
//! its modules from its parent.

use nonos_route_proof::{Network, RouteVerdict};

use super::proofs::census::{census, outside, Admitted, Proc};
use super::proofs::judge::facts::*;
use super::proofs::judge::signed::{Checked, Signed};
use super::proofs::judge::step::{Item, Step};
use super::proofs::judge::{board, Board};

pub const KERNEL: [u8; 32] = [0x11; 32];
pub const KERNEL_ROOT: [u8; 32] = [0x22; 32];
pub const PROGRAM_ROOT: [u8; 32] = [0x33; 32];
pub const LOADER: [u8; 32] = [0x44; 32];
pub const LIST: [u8; 32] = [0x55; 32];
pub const PCR9: [u8; 32] = [0x99; 32];

/// Milliseconds since the kernel started, when the sample was taken.
pub const NOW: u64 = 8_000_000;

pub const fn tree(root: [u8; 32]) -> Tree {
    Tree { root, epoch: 7 }
}

/// The value register 9 holds for the good kernel and for no other. The
/// real one is a hash (check_tests); the rules only compare it.
pub fn pcr9(r: &Record, t: &Tree) -> [u8; 32] {
    if (r.kernel, t.root) == (KERNEL, KERNEL_ROOT) {
        PCR9
    } else {
        [0; 32]
    }
}

pub const RECORD: Record =
    Record { proof: 1, signature: 1, attested: 1, secure_boot: 1, kernel: KERNEL };

/// One process as the kernel shows it, and who admitted it.
#[derive(Clone, Copy)]
pub struct P(pub u32, pub &'static str, pub u64, pub Option<u8>);

pub const CLEAN: [P; 4] = [
    P(1, "init", 0x7FFF, None),
    P(2, "vfs", 0x19, Some(0)),
    P(3, "net.anon", 0x1D, Some(0)),
    P(4, "net.nym", 0x1D, Some(0)),
];

/// A kernel of index 14 under `keys` on a machine whose TPM kept a floor of 13.
pub const fn held(keys: Keys) -> Rollback {
    Rollback::Checked { keeper: Keeper::Tpm, index: 14, floor: 13, keys }
}
pub const HELD: Rollback = held(Keys::Release);

/// The programs as `read` hands them over, with uptime `ms` each.
pub fn programs_aged(all: &[P], ms: u64) -> Programs {
    let proc = |p: &P| Proc { pid: p.0, state: 2, uptime_ms: ms, caps: p.2, name: p.1.as_bytes() };
    let named = |p: &P| Named { name: p.1.as_bytes().to_vec(), started_ms: Some(4_000), caps: p.2 };
    let procs: Vec<Proc<'_>> = all.iter().map(proc).collect();
    let admitted: Vec<Admitted> = all
        .iter()
        .filter_map(|p| Some(Admitted { pid: p.0, caps: p.2, authority: p.3? }))
        .collect();
    let mut listed =
        vec![Listed { pid: 0, measurement: [0xF0; 32], caps: 0, authority: 0, live: None }];
    listed.extend(all.iter().filter_map(|p| {
        Some(Listed {
            pid: p.0,
            measurement: [p.0 as u8; 32],
            caps: p.2,
            authority: p.3?,
            live: Some(named(p)),
        })
    }));
    let unlisted = all
        .iter()
        .filter(|p| p.3.is_none())
        .map(|p| Unlisted { pid: p.0, caps: p.2, why: outside(&proc(p)), named: named(p) })
        .collect();
    Programs { census: census(&procs, &admitted), listed, unlisted, full: false }
}

pub fn programs(all: &[P]) -> Programs {
    programs_aged(all, 60_000)
}

pub fn good() -> Facts {
    let live = |claim| Live { claim, broken: "It is broken.", holds: Some(true), found: 0 };
    Facts {
        loader: Some(Loader::Measured { measurement: LOADER, tree: tree([0x66; 32]) }),
        record: Some(RECORD),
        rollback: Some(HELD),
        trees: Some(Trees { kernel: Some(tree(KERNEL_ROOT)), capsule: Some(tree(PROGRAM_ROOT)) }),
        programs: Some(programs(&CLEAN)),
        registry: Some(LIST),
        route: RouteVerdict::Anonymous(Network::Tor),
        report: None,
        dma: Some(Dma::Held),
        keeps: Some(false),
        live: Some(vec![live("one"), live("two"), live("three"), live("four")]),
        now_ms: Some(NOW),
        format: Some(8),
    }
}

pub fn checked() -> Checked {
    Checked {
        registry: LIST,
        entries: 5,
        pcr8: [8; 32],
        pcr9: PCR9,
        log: true,
        unit: Some("Intel VT-d"),
        dma_held: true,
        unconfined: 0,
        open_devices: 0,
        asked: "10:00:00".into(),
        at_ms: Some(NOW),
        quote: vec![0xA1; 4],
        signature: vec![0xB2; 4],
        key: [0xC3; 64],
    }
}

pub fn with_doc(c: Checked) -> Signed {
    Signed::Checked(Box::new(c))
}

pub fn signed() -> Signed {
    with_doc(checked())
}

pub fn judged(f: &Facts, s: &Signed) -> Board {
    board(f, s, pcr9)
}

pub fn line(f: &Facts, s: &Signed, item: Item) -> Step {
    judged(f, s).step(item).cloned().expect("every item has a line")
}
