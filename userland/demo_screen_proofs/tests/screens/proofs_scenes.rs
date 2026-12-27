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

//! The machines the Proofs screens are drawn on: one that proved everything,
//! and one for each way it can fall short.

use attest_doc_proofs::tpm::{register_9, Machine};
use nonos_boot_check::image::measure;
use nonos_boot_check::Slot;
use nonos_libc::boot_attest::AdmittedLoader;
use nonos_libc::boot_attest::BootAttest;
use nonos_libc::boot_facts::{FloorKeeper, KeyClass, RollbackRecord};
use nonos_libc::scene::{admitted_loader, digest, set, Answer, Proc, Scene};
use nonos_libc::{attest_entries, ZK_PATH_ONLY};
use nonos_policy_proto::{decode_field, Field, Header, HDR_LEN};
use nonos_route_proof::{encode, Board, Network, RouteReport, Stage, ROUTE_DIRECT, ROUTE_TOR};

const VENDOR: Option<u8> = Some(0);

/// The programs of a standard boot, by the names the kernel gives them.
const NAMES: [&str; 31] = [
    "vfs",
    "ramfs",
    "keyring",
    "entropy",
    "crypto",
    "policy",
    "attest",
    "clipboard",
    "driver.virtio_gpu0",
    "driver.virtio_blk0",
    "driver.virtio_net0",
    "driver.xhci0",
    "compositor",
    "wm",
    "input_router",
    "desktop_shell",
    "net.core",
    "net.dns",
    "net.sockets",
    "net.anon",
    "net.nym",
    "audio",
    "power",
    "acpi",
    "installer",
    "launcher",
    "notifier",
    "app.terminal",
    "app.settings",
    "app.file_manager",
    "app.text_editor",
];

fn caps(name: &str) -> u64 {
    match name {
        n if n.starts_with("net.") => 0x1D,
        n if n.starts_with("driver.") => 0xF_801F,
        "wm" | "compositor" | "desktop_shell" => 0x7819,
        _ => 0x1819,
    }
}

fn standard() -> Vec<Proc> {
    let mut all: Vec<Proc> = vec![(1, "init", 0x7FFF, None)];
    all.extend(NAMES.iter().enumerate().map(|(i, n)| (i as u32 + 2, *n, caps(n), VENDOR)));
    all.push((41, "app.about", 0x8000_1819, VENDOR));
    // A worker of app.settings: a row of the table and no program.
    all.push((60, "thread", 0x1819, None));
    all
}

fn signed(challenge: &[u8; 32]) -> Vec<u8> {
    Machine::new(*challenge, attest_entries(), register_9(&digest(3), &digest(5))).document()
}

/// The policy store: the route `chosen`, a byte of nonos_policy_proto::route.
fn store(chosen: u8, ask: &[u8]) -> Option<Vec<u8>> {
    let h = Header::decode(ask)?;
    if decode_field(h.field) != Some(Field::NetworkRoute) {
        return None;
    }
    let mut out = vec![0u8; HDR_LEN];
    Header { payload_len: 1, ..h }.encode(&mut out);
    out.push(chosen);
    Some(out)
}

/// The attest service after Tor posted that it is up.
fn posted(ask: &[u8]) -> Option<Vec<u8>> {
    let report = RouteReport {
        network: Network::Tor,
        stage: Stage::Ready,
        signatures_verified: 7,
        signatures_required: 5,
        nodes: 6812,
        valid_for_ms: 5_400_000,
        routes_open: 2,
        hops_authenticated: 3,
        hops: 3,
        surbs: 0,
        cover_traffic: false,
        reason: 0,
    };
    let mut board = Board::new();
    board.post(b"net.anon", 0x1D, &encode(&report), 0).ok()?;
    let answer = board.answer(4_000);
    let mut out = ask.to_vec();
    out[16..20].copy_from_slice(&(4 + answer.len() as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend(answer);
    Some(out)
}

fn base() -> Scene {
    let answer: Answer = |name, ask| match name {
        "policy" => store(ROUTE_TOR, ask),
        "attest" => posted(ask),
        _ => None,
    };
    let rollback = Some(RollbackRecord::Checked {
        keeper: FloorKeeper::Tpm,
        index: 1,
        floor: 1,
        keys: KeyClass::Release,
    });
    Scene {
        procs: standard(),
        rollback,
        document: Ok(signed),
        answer,
        workers: true,
        threads: &[(60, 30)],
        ..Scene::default()
    }
}

/// Every check of the boot passed and the TPM signed the list.
pub fn verified() {
    set(base());
}

const KERNEL: &[u8] = include_bytes!("../../../../nonos-proof-verify/tests/fixture/kernel.image");
const KERNEL_ROOT: &[u8; 32] =
    include_bytes!("../../../../nonos-proof-verify/tests/fixture/kernel_root.bin");
const KERNEL_TRAILER: &[u8] =
    include_bytes!("../../../../nonos-proof-verify/tests/fixture/kernel.trailer");
const LOADER: &[u8] = include_bytes!("../../../../nonos-boot-measure/src/tests/fixture/loader.efi");
const LOADER_ROOT: &[u8; 32] =
    include_bytes!("../../../../nonos-boot-measure/src/tests/fixture/root.bin");
const LOADER_TRAILER: &[u8] =
    include_bytes!("../../../../nonos-boot-measure/src/tests/fixture/trailer.bin");

/// A boot whose kernel serves its real trailers: the enrolments of the
/// verifier's and the gate's fixtures, each with its real STARK proof, so
/// Check it yourself verifies real bytes.
pub fn live() {
    let mut s = base();
    if let Some(status) = &mut s.status {
        status.kernel_blake3 = measure(Slot::Kernel, KERNEL).expect("measured");
    }
    if let Some(kernel) = s.policy.as_mut().and_then(|p| p.kernel.as_mut()) {
        kernel.root = *KERNEL_ROOT;
    }
    let measurement = measure(Slot::Loader, LOADER).expect("a PE");
    s.loader =
        Some(BootAttest::Measured(AdmittedLoader { measurement, root: *LOADER_ROOT, epoch: 1 }));
    s.trailers = [Some(KERNEL_TRAILER), Some(LOADER_TRAILER)];
    s.document = Ok(signed_live);
    set(s);
}

/// The document of that boot: register 9 as its loader would leave it.
fn signed_live(challenge: &[u8; 32]) -> Vec<u8> {
    let kernel = measure(Slot::Kernel, KERNEL).expect("measured");
    Machine::new(*challenge, attest_entries(), register_9(&kernel, KERNEL_ROOT)).document()
}

/// No TPM: the loader is known by its own word and nothing is signed.
pub fn no_tpm() {
    let loader = Some(BootAttest::SelfReported(admitted_loader()));
    let rollback = Some(RollbackRecord::Checked {
        keeper: FloorKeeper::Disk,
        index: 1,
        floor: 1,
        keys: KeyClass::Release,
    });
    set(Scene { loader, rollback, document: Err(-1), ..base() });
}

/// A development kernel: its place in the tree, and no STARK proof.
pub fn development() {
    let mut s = base();
    if let Some(status) = &mut s.status {
        status.zk_verified = ZK_PATH_ONLY;
    }
    s.loader = Some(BootAttest::NoEvidence);
    s.document = Err(-1);
    set(s);
}

/// An image built with keys of its own: the proof holds, the keys are not the
/// ones of a release.
pub fn own_keys() {
    let keys = KeyClass::Development;
    let keeper = FloorKeeper::Tpm;
    let rollback = Some(RollbackRecord::Checked { keeper, index: 1, floor: 1, keys });
    set(Scene { rollback, ..base() });
}

/// The kernel refused its loader, and a program runs that nothing admitted.
pub fn refused() {
    let mut s = base();
    s.loader = Some(BootAttest::Refused(7));
    s.procs.push((57, "helper", 0x1D, None));
    s.boot_flags = 1 << 5;
    s.answer = |name, ask| (name == "policy").then(|| store(ROUTE_DIRECT, ask)).flatten();
    s.document = Err(-1);
    set(s);
}

/// More programs than any window shows, one on a signature alone.
pub fn crowded() {
    let mut s = base();
    for i in 0..60 {
        let name: &'static str = Box::leak(format!("service_{i:02}").into_boxed_str());
        s.procs.push((100 + i, name, 0x19, VENDOR));
    }
    s.procs.push((170, "app.community_player", 0x181D, Some(255)));
    set(s);
}

/// A program that nothing admitted, with the widest name the kernel keeps.
pub fn long_name() {
    let mut s = base();
    s.procs.push((57, "WWWWWWWWWWWWWWWWWWWWWWWW", 0x1D, None));
    set(s);
}

/// Nothing answers.
pub fn silent() {
    set(Scene {
        status: None,
        policy: None,
        loader: None,
        rollback: None,
        document: Err(-1),
        answers: false,
        answer: |_, _| None,
        ..base()
    });
}
