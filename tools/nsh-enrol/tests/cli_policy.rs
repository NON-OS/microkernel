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

//! `nsh-enrol client-policy` run whole: the file it writes opens under the
//! policy key id it prints, in any flag order, and a policy a client would
//! refuse is never written.

use nsh_attest::policy::file::{open, Addr, FileError};

mod common;
use common::{fresh, run, said};

const RELEASES: &str = "# one release\nrelease 0.9.4 \
    0101010101010101010101010101010101010101010101010101010101010101 \
    0202020202020202020202020202020202020202020202020202020202020202 \
    0303030303030303030303030303030303030303030303030303030303030303 \
    0404040404040404040404040404040404040404040404040404040404040404 -\n";

/// A directory holding a policy key, an authority key and a releases file.
fn fleet(name: &str) -> std::path::PathBuf {
    let d = fresh(name);
    for dir in ["policy", "auth"] {
        std::fs::create_dir_all(d.join(dir)).expect("a key directory");
        assert!(run(&d, &["keygen", "--out", dir]).status.success());
    }
    std::fs::write(d.join("releases"), RELEASES).expect("releases");
    d
}

fn make(d: &std::path::Path, hosts: &[&str], out: &str) -> std::process::Output {
    let mut args = vec!["client-policy", "--key", "policy/authority.secret", "--serial", "3"];
    args.extend(["--fleet", "0a0b0c0d0e0f00010203040506070809", "--releases", "releases"]);
    args.extend(["--authority", "auth/authority.public", "--out", out]);
    hosts.iter().for_each(|h| args.extend(["--host", h]));
    run(d, &args)
}

#[test]
fn the_file_written_opens_under_the_printed_key_id() {
    let d = fleet("policy-ok");
    let o = make(&d, &["vault.lane=10.77.0.2@22", "Alpha.lane=10.77.0.3,fd00::3@2222"], "p");
    assert!(o.status.success(), "{}", said(&o));
    let id = said(&o).trim().rsplit(' ').next().expect("an id").to_string();
    let anchor = nsh_enrol::hex::array::<32>(&id, "id").expect("hex");
    let opened = open(&std::fs::read(d.join("p")).expect("written"), &anchor, 3).expect("opens");
    let names: Vec<&str> = opened.hosts.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(names, ["alpha.lane", "vault.lane"]);
    let alpha = opened.host("alpha.lane").expect("alpha");
    let v6 = Addr::V6([0xfd, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3]);
    assert_eq!((alpha.port, &alpha.addrs[..]), (2222, &[Addr::V4([10, 77, 0, 3]), v6][..]));
    assert_eq!(
        open(&std::fs::read(d.join("p")).expect("p"), &anchor, 4).err(),
        Some(FileError::Rollback)
    );
    let again = make(&d, &[], "p");
    assert!(!again.status.success(), "a written policy is never replaced");
}

#[test]
fn a_policy_a_client_would_refuse_is_not_written() {
    let d = fleet("policy-refused");
    let twice = make(&d, &["a.lane=10.0.0.1@22", "a.lane=10.0.0.2@22"], "twice");
    assert!(said(&twice).contains("Order"), "{}", said(&twice));
    let shape = make(&d, &["a..lane=10.0.0.1@22"], "shape");
    assert!(said(&shape).contains("Format"), "{}", said(&shape));
    for bad in ["a.lane=10.0.0.1", "a.lane=host@22", "a.lane@22", "a.lane=10.0.0.1@x"] {
        let o = make(&d, &[bad], "bad");
        assert!(said(&o).starts_with("nsh-enrol: invalid host"), "{bad}: {}", said(&o));
    }
    for f in ["twice", "shape", "bad"] {
        assert!(!d.join(f).exists(), "{f} was written");
    }
}
