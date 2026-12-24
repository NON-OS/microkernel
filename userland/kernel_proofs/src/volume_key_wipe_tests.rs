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

//! The data volume's key, and what is made from it, wiped where a path of
//! the volume holds a copy of its own, read from src as it ships: from
//! where the copy is held to its wipe there is no return and no `?`, and
//! the answer is given only once the wipe is done. The values are never
//! read: only the code.

/// The file under src/fs/blockfs_volume, the function in it, where the copy
/// is held from, its last use, and its wipe.
const SITES: &[(&str, &str, &str, &str, &str)] = &[(
    "open_into.rs",
    "pub(in super::super) fn open_into(",
    "let (mut key, keyed) = match read_key_header()? {",
    "let done = mount_or_format(&key, plan, &keyed).map(|mount| install(v, plan, key, mount));",
    "secure_zero(&mut key);",
)];

fn read(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../src/fs/blockfs_volume")
        .join(file);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn at(text: &str, needle: &str, file: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("{file}: missing `{needle}`"))
}

#[test]
fn each_copy_of_the_key_is_wiped_on_every_way_out() {
    for &(file, scope, held, used, wipe) in SITES {
        let whole = read(file);
        let src = &whole[at(&whole, scope, file)..];
        let h = at(src, held, file);
        // Held once the statement that makes it has answered.
        let from = h + at(&src[h..], "};", file) + 2;
        let u = at(src, used, file);
        let w = at(src, wipe, file);
        assert!(from <= u && u < w, "{file}: the copy is used, then wiped");
        let span = &src[from..w];
        assert!(
            !span.contains("return") && !span.contains('?'),
            "{file}: a way out before the wipe"
        );
        let rest = src[w + wipe.len()..].trim_start().strip_prefix("done").map(str::trim_start);
        assert!(
            rest.is_some_and(|r| r.starts_with('}')),
            "{file}: the answer is given only after the wipe"
        );
    }
}

#[test]
fn a_volume_state_takes_its_key_with_it_as_it_drops() {
    let state = read("state.rs");
    let d = at(&state, "impl Drop for VolumeState {", "state.rs");
    let body = &state[d..d + at(&state[d..], "\n}\n", "state.rs")];
    assert!(body.contains("fn drop(&mut self) {"), "state.rs: no drop");
    assert!(
        body.contains("secure_zero_slice(&mut self.key);"),
        "state.rs: the drop leaves the key"
    );
}

#[test]
fn an_install_wipes_the_copy_it_was_given_once_the_volume_holds_it() {
    let f = "opened.rs";
    let src = read(f);
    let held = at(&src, "*v = Some(VolumeState { key, mount });", f);
    let wipe = at(&src, "crate::crypto::constant_time::secure_zero(&mut key);", f);
    assert!(src.contains("mut key: [u8; 32],"), "{f}: the copy is not its own to wipe");
    assert!(
        held < wipe && !src[held..wipe].contains("return"),
        "{f}: the wipe follows the install"
    );
}

#[test]
fn a_seal_or_wrap_the_aead_refused_keeps_no_key() {
    for (f, kept) in [
        ("key_seal.rs", "sealed.key_and_tag = buf;"),
        ("key_wrap.rs", "w.key_and_tag = buf;"),
        ("handover/seal.rs", "Some(Record { nonce, key_and_tag: buf })"),
    ] {
        let src = read(f);
        let sealed = at(&src, "let done = aead_encrypt_in_place(", f);
        let refused = sealed + at(&src[sealed..], "if !done {", f);
        let wipe = refused + at(&src[refused..], "secure_zero(&mut buf);", f);
        let stored = at(&src, kept, f);
        assert!(
            sealed < refused && refused < wipe && wipe < stored,
            "{f}: the key is kept before it is wiped"
        );
        assert!(!src[refused..wipe].contains("return"), "{f}: a way out before the wipe");
    }
}

#[test]
fn a_create_with_no_key_to_seal_under_wipes_the_drawn_key() {
    let f = "passphrase_create.rs";
    let src = read(f);
    let drawn = at(&src, "fill_random_bytes_secure(&mut key)", f);
    let stretched = at(&src, "let mut kek = match stretch(passphrase, &sealed) {", f);
    let refused = stretched + at(&src[stretched..], "Err(e) => {", f);
    let wipe = refused + at(&src[refused..], "secure_zero(&mut key);", f);
    let answer = refused + at(&src[refused..], "return Err(e);", f);
    assert!(drawn < stretched && wipe < answer, "{f}: the refusal leaves the drawn key");
    // From the end of the draw, which has its own refusal, to the stretch.
    let between = &src[drawn + at(&src[drawn..], ";", f) + 1..stretched];
    assert!(
        !between.contains('?') && !between.contains("return"),
        "{f}: a way out after the key is drawn"
    );
}

#[test]
fn a_fresh_key_that_could_not_be_wrapped_is_wiped_before_the_refusal() {
    let f = "key_pick.rs";
    let src = read(f);
    let fresh = &src[at(&src, "pub(super) fn fresh()", f)..at(&src, "pub(super) fn kek()", f)];
    let refused = at(fresh, "let Some(wrapped) = wrapped else {", f);
    let wipe = refused + at(&fresh[refused..], "secure_zero(&mut key);", f);
    let answer = refused + at(&fresh[refused..], "return Err(VolumeError::Unopenable);", f);
    assert!(wipe < answer, "{f}: the refusal leaves the key");
    assert!(
        !fresh.contains(".ok_or(VolumeError::Unopenable)?"),
        "{f}: a way out that leaves the key"
    );
}

#[test]
fn the_key_a_handover_reads_back_for_its_check_is_wiped() {
    let f = "handover/prepare.rs";
    let src = read(f);
    let back = at(&src, "let mut back = seal::unwrap(&hk, &r, &s);", f);
    let same = at(&src, "let same = back.as_ref() == Some(key);", f);
    let wipe = at(&src, "if let Some(k) = back.as_mut() {", f);
    let zero = wipe + at(&src[wipe..], "secure_zero(k);", f);
    assert!(back < same && same < wipe && wipe < zero, "{f}: the key read back outlives its check");
    assert!(!src.contains("== Some(*key)"), "{f}: a copy of the key made for the check");
}
