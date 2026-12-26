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
//! Packed objects read in windows: an object out of a stored pack costs the
//! bytes it and its delta chain occupy, not the pack or its whole index;
//! every object of a pack git made and deltified reads back as git reads it;
//! a pack past 2 GiB is found through the index's 64-bit table; a body that
//! inflates to another size than its header says is refused; and a valid
//! stream longer than the first window is still read whole.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use common::{git_available, DirStorage, Scratch};
use nonos_git::{
    compress, contains_object, pack_lookup_in, read_object, read_pack_at, ObjectId, ObjectKind,
};

fn g(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=t", "-c", "user.email=t@e"])
        // No maintenance of git's own beside the test: it packs in the
        // background after a commit, and races the repack below.
        .args(["-c", "gc.auto=0", "-c", "maintenance.auto=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Every object git holds, raw, from one cat-file --batch.
fn all_objects(dir: &Path) -> BTreeMap<ObjectId, (String, Vec<u8>)> {
    let ids = g(dir, &["cat-file", "--batch-all-objects", "--batch-check=%(objectname)"]);
    let mut child = Command::new("git")
        .current_dir(dir)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Written from another thread: cat-file answers as it reads, and both
    // pipes would fill if this wrote everything before reading.
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(ids.as_bytes()));
    let out = child.wait_with_output().unwrap().stdout;
    writer.join().unwrap().unwrap();
    let mut map = BTreeMap::new();
    let mut at = 0;
    while at < out.len() {
        let end = at + out[at..].iter().position(|b| *b == b'\n').unwrap();
        let head = std::str::from_utf8(&out[at..end]).unwrap();
        let mut parts = head.split(' ');
        let id = ObjectId::from_hex(parts.next().unwrap()).unwrap();
        let kind = parts.next().unwrap().to_string();
        let size: usize = parts.next().unwrap().parse().unwrap();
        let body = out[end + 1..end + 1 + size].to_vec();
        map.insert(id, (kind, body));
        at = end + 1 + size + 1;
    }
    map
}

fn kind_name(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::Commit => "commit",
        ObjectKind::Tree => "tree",
        ObjectKind::Blob => "blob",
        ObjectKind::Tag => "tag",
    }
}

#[test]
fn one_object_costs_its_own_bytes_and_every_object_reads_as_git_reads_it() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("pack_windows_read");
    let dir = scratch.path.join("repo");
    fs::create_dir_all(&dir).unwrap();
    g(&dir, &["init", "--quiet", "-b", "main"]);
    // 1000 files of varied text over three commits, so git repack deltifies.
    let mut x: u64 = 1;
    for round in 0..3 {
        for n in 0..1000 {
            let mut text = String::new();
            for l in 0..40 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                let v = if l == round * 7 { x } else { (n * 1000 + l) as u64 };
                text.push_str(&format!("{n:04} {l:02} {v:016x}\n"));
            }
            let path = dir.join(format!("d{}/f{n}", n % 37));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        g(&dir, &["add", "-A"]);
        g(&dir, &["commit", "--quiet", "-m", &format!("round {round}")]);
    }
    g(&dir, &["repack", "-a", "-d", "-f", "-q", "--depth=50", "--window=250"]);
    let packs: Vec<_> = fs::read_dir(dir.join(".git/objects/pack"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "pack"))
        .collect();
    assert_eq!(packs.len(), 1);
    let pack_size = packs[0].metadata().unwrap().len();
    let idx_size = fs::metadata(packs[0].path().with_extension("idx")).unwrap().len();

    let objects = all_objects(&dir);
    assert!(objects.len() > 3000, "{} objects", objects.len());
    let deltas = g(&dir, &["verify-pack", "-v", packs[0].path().to_str().unwrap()])
        .lines()
        .filter(|l| l.split_whitespace().count() == 7)
        .count();
    assert!(deltas > 1000, "git made {deltas} deltas");

    let storage = DirStorage::new(dir.clone());
    for (id, (kind, body)) in &objects {
        let (k, content) = read_object(&storage, ".git", id).unwrap();
        assert_eq!((kind_name(k), &content), (kind.as_str(), body), "{}", id.to_hex());
    }

    // One blob, measured: the index's fanout and one first-byte slice, the
    // offset, and the chain's windows; a sliver of either file.
    let blob = ObjectId::from_hex(g(&dir, &["rev-parse", "main:d19/f500"]).trim()).unwrap();
    let fresh = DirStorage::new(dir.clone());
    read_object(&fresh, ".git", &blob).unwrap();
    let read = fresh.bytes_read();
    eprintln!("one blob: read {read} bytes of a {pack_size}-byte pack and {idx_size}-byte index");
    assert!(
        read < 64 * 1024,
        "read {read} bytes of a {pack_size}-byte pack and {idx_size}-byte index"
    );
    assert!(read * 20 < pack_size + idx_size);
    let absent = ObjectId::from_hex("ffffffffffffffffffffffffffffffffffffffff").unwrap();
    let fresh = DirStorage::new(dir.clone());
    assert!(contains_object(&fresh, ".git", &blob) && !contains_object(&fresh, ".git", &absent));
    assert!(fresh.bytes_read() < 4 * 1024, "{} bytes to look up two ids", fresh.bytes_read());
}

/// An index of one object at `offset`, written as git writes v2: a 31-bit
/// offset, or past 2 GiB the top bit and a 64-bit entry.
fn one_object_index(id: &ObjectId, offset: u64) -> Vec<u8> {
    let mut idx = vec![0xFF, 0x74, 0x4F, 0x63, 0, 0, 0, 2];
    for b in 0..256u32 {
        let n = u32::from(b >= u32::from(id.as_bytes()[0]));
        idx.extend_from_slice(&n.to_be_bytes());
    }
    idx.extend_from_slice(id.as_bytes());
    idx.extend_from_slice(&0u32.to_be_bytes()); // crc
    if offset < 0x8000_0000 {
        idx.extend_from_slice(&(offset as u32).to_be_bytes());
    } else {
        idx.extend_from_slice(&0x8000_0000u32.to_be_bytes());
        idx.extend_from_slice(&offset.to_be_bytes());
    }
    idx.extend_from_slice(&[0; 40]); // the two trailing checksums
    idx
}

#[test]
fn an_offset_past_two_gib_is_read_from_the_index_s_64_bit_table() {
    let id = ObjectId::from_hex("5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e").unwrap();
    let other = ObjectId::from_hex("5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5f").unwrap();
    assert_eq!(pack_lookup_in(one_object_index(&id, 12).as_slice(), &id), Some(12));
    let big = 0x2_0000_0123u64;
    let idx = one_object_index(&id, big);
    assert_eq!(pack_lookup_in(idx.as_slice(), &id), Some(big));
    assert_eq!(pack_lookup_in(idx.as_slice(), &other), None);
    // The 64-bit table cut off: nothing, rather than a wrong offset.
    let cut = &idx[..idx.len() - 40 - 4];
    assert_eq!(pack_lookup_in(cut, &id), None);
    // A fanout that runs backwards finds nothing.
    let mut bad = one_object_index(&id, 12);
    bad[8 + 0x5e * 4 + 3] = 2;
    assert_eq!(pack_lookup_in(bad.as_slice(), &id), None);
}

/// A pack's bytes before an entry, so offsets are as a pack has them.
fn entry(type_bits: u8, size: usize, body: &[u8]) -> Vec<u8> {
    let mut out = b"PACK\0\0\0\x02\0\0\0\x01".to_vec();
    let mut left = size;
    let mut byte = (type_bits << 4) | (left as u8 & 0x0F);
    left >>= 4;
    while left > 0 {
        out.push(byte | 0x80);
        byte = left as u8 & 0x7F;
        left >>= 7;
    }
    out.push(byte);
    out.extend_from_slice(body);
    out
}

fn none(_: &ObjectId) -> Option<usize> {
    None
}

#[test]
fn a_body_that_inflates_to_another_size_than_declared_is_refused() {
    let data = b"hello\n";
    let good = entry(3, data.len(), &compress(data));
    assert_eq!(
        read_pack_at(good.as_slice(), 12, &none, 0).unwrap(),
        (ObjectKind::Blob, data.to_vec())
    );
    for size in [data.len() - 1, data.len() + 1, 0] {
        let lying = entry(3, size, &compress(data));
        assert!(read_pack_at(lying.as_slice(), 12, &none, 0).is_err(), "declared {size}");
    }
}

/// `data` as zlib with `padding` empty stored blocks before it: valid, and
/// far longer than any deflate of `data` is.
fn padded_zlib(data: &[u8], padding: usize) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    for _ in 0..padding {
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0xFF, 0xFF]);
    }
    out.push(0x01);
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(&(!(data.len() as u16)).to_le_bytes());
    out.extend_from_slice(data);
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

#[test]
fn a_valid_stream_longer_than_the_first_window_is_read_and_a_cut_one_is_refused() {
    let data = b"padded out\n";
    for padding in [0, 40, 1000] {
        let z = padded_zlib(data, padding);
        let pack = entry(3, data.len(), &z);
        let got = read_pack_at(pack.as_slice(), 12, &none, 0).unwrap();
        assert_eq!(got.1, data.to_vec(), "{padding} empty blocks");
        // Cut anywhere before its end: an error, never a loop.
        for cut in [pack.len() - 1, pack.len() - 5, 13] {
            assert!(read_pack_at(&pack[..cut], 12, &none, 0).is_err());
        }
    }
}
