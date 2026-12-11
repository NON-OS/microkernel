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

//! The DRIVE kind of the family seal: a bit of its own beside LOCAL and
//! PUBLISHER, inside ALL, and written by MkDriveProof only after the image
//! was proved to be the file of the drive.

const KIND: &str = include_str!("../../../../src/process/foreign/seal/kind.rs");
const CALL: &str = include_str!("../../../../src/syscall/microkernel/drive_proof.rs");

fn value(name: &str) -> u8 {
    let line = KIND.lines().find(|l| l.contains(&format!("const {name}: u8 = "))).expect(name);
    line.rsplit("= ").next().unwrap().trim_end_matches(';').parse().expect("a number")
}

#[test]
fn drive_is_a_bit_of_its_own() {
    let (local, publisher, drive) = (value("LOCAL"), value("PUBLISHER"), value("DRIVE"));
    for k in [local, publisher, drive] {
        assert_eq!(k.count_ones(), 1, "{k} is not one bit");
    }
    assert_eq!(local & publisher | local & drive | publisher & drive, 0);
    assert!(KIND.contains("pub(crate) const ALL: u8 = LOCAL | PUBLISHER | DRIVE;"));
}

#[test]
fn the_measurement_follows_the_proof() {
    let cmp = CALL.find("Ok(d) if d == w.digest => {}").expect("the compare");
    let seal = CALL.find("crate::process::foreign::seal::measured(&w.digest, DRIVE);").expect("the seal");
    assert!(cmp < seal);
    assert_eq!(CALL.matches("seal::measured(").count(), 1);
}
