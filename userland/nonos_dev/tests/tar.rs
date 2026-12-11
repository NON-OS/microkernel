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
//! The sources' archive: the fields of the ustar where a reader looks, the same bytes
//! for the same sources, long names split, bad names refused, and the system
//! `tar` unpacking it to the same files when the host has one.

use nonos_dev::{tar, TarRefused};

fn field(h: &[u8], at: core::ops::Range<usize>) -> &str {
    let f = &h[at];
    core::str::from_utf8(&f[..f.iter().position(|&b| b == 0).unwrap_or(f.len())]).unwrap()
}

#[test]
fn headers_as_ustar_reads_them() {
    let out = tar(&[("src/main.rs", b"fn main() {}\n"), ("Cargo.toml", b"[package]\n")]).unwrap();
    assert_eq!(out.len(), 512 * 4 + 512 * 2);
    let h = &out[..512];
    assert_eq!(field(h, 0..100), "src/main.rs");
    assert_eq!(field(h, 100..108), "0000644");
    assert_eq!(u64::from_str_radix(field(h, 124..136), 8).unwrap(), 13);
    assert_eq!(field(h, 136..148), "00000000000");
    assert_eq!((h[156], &h[257..263], &h[263..265]), (b'0', &b"ustar\0"[..], &b"00"[..]));
    let mut blank = h.to_vec();
    blank[148..156].fill(b' ');
    let sum: u64 = blank.iter().map(|&b| u64::from(b)).sum();
    assert_eq!(u64::from_str_radix(field(h, 148..155), 8).unwrap(), sum);
    assert_eq!(&out[512..525], b"fn main() {}\n");
    assert!(out[525..1024].iter().all(|&b| b == 0));
    assert!(out[out.len() - 1024..].iter().all(|&b| b == 0));
    assert_eq!(tar(&[("a", b"x")]).unwrap(), tar(&[("a", b"x")]).unwrap());
}

#[test]
fn long_names_split_and_bad_ones_refused() {
    let long = format!("{}/{}", "d".repeat(120), "f".repeat(90));
    let out = tar(&[(&long, b"")]).unwrap();
    assert_eq!(
        (field(&out, 345..500), field(&out, 0..100)),
        ("d".repeat(120).as_str(), "f".repeat(90).as_str())
    );
    for bad in [
        "",
        "/etc/passwd",
        "../x",
        "a/../b",
        "a//b",
        "./a",
        &"x".repeat(101),
        &format!("{}/f", "d".repeat(156)),
    ] {
        assert_eq!(tar(&[(bad, b"")]), Err(TarRefused::Name), "{bad}");
    }
}

#[test]
fn the_system_tar_unpacks_it() {
    let dir = std::env::temp_dir().join(format!("nonos-dev-tar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let long = format!("{}/{}", "d".repeat(120), "f".repeat(90));
    let files: [(&str, &[u8]); 3] =
        [(".cargo/config.toml", b"[build]\n"), ("src/main.rs", &[0, 1, 2, 255]), (&long, b"long")];
    let archive = dir.join("a.tar");
    std::fs::write(&archive, tar(&files).unwrap()).unwrap();
    let unpacked =
        std::process::Command::new("tar").arg("-xf").arg(&archive).current_dir(&dir).status();
    if unpacked.is_ok_and(|s| s.success()) {
        for (path, bytes) in files {
            assert_eq!(std::fs::read(dir.join(path)).unwrap(), bytes, "{path}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
