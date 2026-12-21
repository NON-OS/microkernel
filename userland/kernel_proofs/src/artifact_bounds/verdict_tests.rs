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

//! A verdict travels with the image it was made from: the start maps the
//! bytes of an image only for a verdict whose measurement is the digest of
//! those bytes (src/security/capsule_attest/bound.rs, run here), and the
//! loader every start goes through refuses ENOEXEC before it maps anything
//! otherwise (runner/install/load_elf_into_pid.rs, read as text), each start
//! handing it the measurement of the verdict it was given.

use super::bound::mapped;
use super::measured_tests::{naming, only, read, SPAWN};

const LOAD: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs"
);
const BOUND: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/measured_bytes.rs"
);
const ERRNO: &str = include_str!("../../../../src/syscall/microkernel/proc_spawn/errno.rs");

fn digest(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

#[test]
fn a_verdict_of_the_image_maps_its_bytes() {
    for image in [&b"\x7fELF a program"[..], &[0u8; 4096][..], &[][..]] {
        let d = digest(image);
        assert_eq!(mapped(&d, &d, image), Some(image));
    }
}

#[test]
fn a_forced_mismatch_maps_nothing() {
    let image = b"\x7fELF the program the start maps";
    let d = digest(image);
    // A verdict of another image: the bytes it proved differ in one byte.
    let mut other = image.to_vec();
    other[4] ^= 1;
    assert_eq!(mapped(&digest(&other), &d, image), None);
    // Every bit of the measurement is compared.
    for at in 0..256 {
        let mut forced = d;
        forced[at / 8] ^= 1 << (at % 8);
        assert_eq!(mapped(&forced, &d, image), None, "bit {at}");
    }
    assert_eq!(mapped(&[0; 32], &d, image), None);
}

#[test]
fn the_loader_refuses_enoexec_before_it_maps() {
    let bound = &BOUND[BOUND.find("pub(super) fn bound<'i>(").expect("the comparison")..];
    let refuse = "let Some(elf) = mapped(measurement, image.digest(), image.bytes()) else {";
    let refuse = bound.find(refuse).expect("the bytes come from the comparison alone");
    let refused = &bound[refuse..refuse + bound[refuse..].find("};").expect("its end")];
    assert!(refused.contains("return Err(SpawnError::ElfLoad);"), "a mismatch starts");
    let load = &LOAD[LOAD.find("pub(super) fn load_elf_into_pid(").expect("the loader")..];
    let checked = load.find("let elf = super::measured_bytes::bound(image, measurement)?;");
    let maps = load.find("load_elf_entry_into(elf, asid)").expect("the map");
    assert!(checked.expect("the loader asks the comparison") < maps, "mapped before it");
    let bound = format!("{SPAWN}runner/install/measured_bytes.rs");
    only("image.bytes()", &[&bound]);
    assert!(ERRNO.contains("LoadError::Spawn(SpawnError::ElfLoad) => ERRNO_NOEXEC,"));
}

#[test]
fn every_start_loads_its_image_under_its_verdict() {
    let verified = read(&format!("{SPAWN}runner/verified.rs"));
    assert!(
        verified.contains("let (image, spec) = (MeasuredImage::of(spec.elf), spec.imageless());")
    );
    assert!(verified.contains("super::image_start::spawn_image(launch, trust_anchor, now_ms,"));
    let start = read(&format!("{SPAWN}runner/image_start.rs"));
    assert!(start.contains("spawn_measured(image, &preflighted.proved, &params)"));
    let load = "load_elf_into_pid((image, verdict.measurement()), pid, ";
    for (route, verdict, loads) in [
        ("install/install.rs", "    verdict: &Proved,\n", load),
        ("install/local.rs", "    verdict: &Admitted,\n", "finish((image, verdict), params, pid)"),
        ("install/local_finish.rs", "(image, verdict): (&MeasuredImage<'_>, &Admitted),", load),
        (
            "install/copy.rs",
            "    verdict: &Admitted,\n",
            "let measured = (image, verdict.measurement());",
        ),
    ] {
        let text = read(&format!("{SPAWN}runner/{route}"));
        assert!(text.contains(verdict) && text.contains(loads), "{route}");
        assert!(
            !text.contains("pub elf:") && !text.contains("params.elf"),
            "{route}: a second image"
        );
    }
    let mut loaders = naming("load_elf_into_pid(");
    loaders.retain(|f| !f.ends_with("load_elf_into_pid.rs"));
    assert_eq!(loaders.len(), 3, "every load is one of the three routes: {loaders:?}");
    let spec = read(&format!("{SPAWN}spec.rs"));
    let imageless = &spec[spec.find("pub(crate) struct CapsuleSpecImageless").expect("the spec")..];
    assert!(!imageless[..imageless.find('}').expect("its end")].contains("elf"));
    assert!(!read(&format!("{SPAWN}runner/install/params.rs")).contains("pub elf:"));
}
