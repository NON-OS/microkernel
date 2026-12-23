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
//! One app built as `nonos dev build` builds it and listed as
//! `nonos dev publish` lists it: the Rust template manifest, the program,
//! its v5 trailer and developer root from nonos_dev_root, the release from
//! nonos_dev_listing, and the receipt of the build named as anchor 3.

pub mod proven;
pub mod quoted;
pub mod receipt;

use nonos_dev_listing::{parts, release, Built};
use nonos_dev_release_check::{Checked, Refused, Release};
use nonos_hash::sha256;
use nonos_marketplace_abi::CapsuleRelease;

pub const MANIFEST: &[u8] = include_bytes!("../../../nonos_dev/templates/rust/app.manifest");
pub const PROGRAM: &[u8] = b"\x7fELF the program nonos dev build wrote";
pub const OTHER: &[u8] = b"\x7fELF another program";
pub const RECIPE: [u8; 32] = [7; 32];

pub struct App {
    pub required: u64,
    pub program: Vec<u8>,
    pub trailer: Vec<u8>,
    pub root: [u8; 32],
    pub receipt: Vec<u8>,
    pub release: CapsuleRelease,
}

pub fn hash(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

/// The app built from `program`, its release naming the receipt
/// `receipt` makes for the trailer of the build.
pub fn app_with(program: &[u8], receipt: impl FnOnce(&[u8]) -> Vec<u8>) -> App {
    let m = nonos_dev::parse(MANIFEST).unwrap();
    let proof = nonos_dev_root::app_proof_of(program, m.required).unwrap();
    let receipt = receipt(&proof.trailer);
    let built = Built {
        manifest: &m,
        manifest_bytes: MANIFEST,
        program,
        recipe: RECIPE,
        tag: b"the start tag of the building machine",
        trailer: &proof.trailer,
        root: proof.root,
        publisher_name: "this machine",
        description: "a first app",
        receipt: &receipt,
    };
    let release = release(&parts(&built));
    let (trailer, root) = (proof.trailer, proof.root);
    App { required: m.required, program: program.to_vec(), trailer, root, receipt, release }
}

/// The app built from `program` with the receipt its build wrote, quoted
/// at publish for the key of the listing.
pub fn app(program: &[u8]) -> App {
    app_with(program, |t| quoted::quoted_build(program, RECIPE, sha256(t), quoted::PUBLISHER))
}

/// The fields the check reads, as the market serves them.
pub fn fields(r: &CapsuleRelease) -> Release<'_> {
    Release {
        package_hash: r.package_hash,
        zk_trailer_hash: r.zk_trailer_hash,
        proof_anchors: r.ext.as_ref().map_or(&[][..], |x| x.proof_anchors.as_slice()),
        capabilities: &r.required_capabilities,
        publisher: quoted::PUBLISHER,
    }
}

/// Check `a` as the market serves it.
pub fn run(a: &App) -> Result<Checked, Refused> {
    nonos_dev_release_check::check(&fields(&a.release), &a.program, &a.trailer, &a.receipt)
}

/// The proof anchors of the release of `a`.
pub fn anchors(a: &mut App) -> &mut Vec<[u8; 32]> {
    &mut a.release.ext.as_mut().unwrap().proof_anchors
}

/// `a` is refused as `want`, at check `step`.
pub fn refused(a: &App, want: Refused, step: u8) {
    assert_eq!(run(a), Err(want.clone()));
    assert_eq!(want.step(), step);
}

/// `a` with `trailer`, listed again by its publisher: the trailer hash,
/// the receipt of the build for that trailer, quoted, and anchor 3.
pub fn with_trailer(a: &mut App, trailer: Vec<u8>) {
    a.release.zk_trailer_hash = hash(&trailer);
    a.receipt = quoted::quoted_build(&a.program, RECIPE, sha256(&trailer), quoted::PUBLISHER);
    a.trailer = trailer;
    let named = hash(&a.receipt);
    anchors(a)[3] = named;
}
