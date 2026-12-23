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
//! The words of a backup file saved here and opened again give the same
//! nox1 address as the words themselves.

use nonos_backup::job::{run, text, Done, Job};
use nonos_backup::phrase::Phrase;
use nonos_lock::argon2::Params;
use shield_wire::field;

use super::super::pool_address;

const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                     abandon abandon about";
const FAST: Params = Params { m_kib: 65_536, t: 3, p: 1 };

#[test]
fn a_restored_backup_has_the_same_private_address() {
    let job = Job::Seal {
        words: WORDS.as_bytes().to_vec(),
        password: b"twelve chars".to_vec(),
        salt: [7; 32],
        fingerprint: [1; 4],
        day: 0,
    };
    let Done::File(file) = run(job, FAST, &mut || {}) else { panic!("no file") };
    let open = Job::Open { file, password: b"twelve chars".to_vec() };
    let Done::Words(p, _) = run(open, FAST, &mut || {}) else { panic!("it opens") };
    assert_eq!(Some(&p), Phrase::read(WORDS.as_bytes()).as_ref());
    let words = String::from_utf8(text(p.words()).unwrap()).unwrap();
    let address = |w: &str| {
        let v = pool_address(&[w]).expect("an address");
        String::from(field(v.text(), "address").expect("its text"))
    };
    assert_eq!(address(&words), address(WORDS));
}
