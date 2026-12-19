// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for (name, data) in files {
        out.extend(u32::try_from(name.len()).expect("a short name").to_le_bytes());
        out.extend(name.as_bytes());
        out.extend(u32::try_from(data.len()).expect("a small file").to_le_bytes());
        out.extend(*data);
    }
    out.extend(0u32.to_le_bytes());
    out
}

fn dir(case: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("nonos-unpack-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    assert!(fs::create_dir_all(&d).is_ok());
    d
}

#[test]
fn every_file_is_written_under_the_work_directory() {
    let d = dir("ok");
    let bytes =
        pack(&[("rust/lib/a.rlib", b"abc"), ("work/hello.rs", b"fn main() {}"), ("e", b"")]);
    assert_eq!(unpack(bytes.as_slice(), &d), Ok(3));
    assert_eq!(fs::read(d.join("rust/lib/a.rlib")).ok(), Some(b"abc".to_vec()));
    assert_eq!(fs::read(d.join("work/hello.rs")).ok(), Some(b"fn main() {}".to_vec()));
    assert_eq!(fs::read(d.join("e")).ok(), Some(Vec::new()));
    assert!(fs::remove_dir_all(&d).is_ok());
}

#[test]
fn a_name_that_climbs_out_or_repeats_is_refused() {
    for (case, name) in [("up", "../x"), ("abs", "/etc/x"), ("dot", "a/./b"), ("empty", "a//b")] {
        let d = dir(case);
        assert!(unpack(pack(&[(name, b"x")]).as_slice(), &d).is_err(), "{name}");
        assert!(fs::remove_dir_all(&d).is_ok());
    }
    let d = dir("twice");
    assert!(unpack(pack(&[("a", b"1"), ("a", b"2")]).as_slice(), &d).is_err());
    assert_eq!(fs::read(d.join("a")).ok(), Some(b"1".to_vec()));
    assert!(fs::remove_dir_all(&d).is_ok());
}

#[test]
fn a_cut_or_padded_or_foreign_stream_is_refused() {
    let whole = pack(&[("a", b"0123456789")]);
    for (case, bytes) in [
        ("cut", whole[..whole.len() - 7].to_vec()),
        ("end", whole[..whole.len() - 2].to_vec()),
        ("pad", [whole.clone(), vec![0]].concat()),
        ("magic", [b"NRTPACK2".to_vec(), whole[8..].to_vec()].concat()),
    ] {
        let d = dir(case);
        assert!(unpack(bytes.as_slice(), &d).is_err(), "{case}");
        assert!(fs::remove_dir_all(&d).is_ok());
    }
    let d = dir("long");
    let mut long = MAGIC.to_vec();
    long.extend(256u32.to_le_bytes());
    assert_eq!(unpack(long.as_slice(), &d), Err("a name of 256 bytes".to_string()));
    assert!(fs::remove_dir_all(&d).is_ok());
}
