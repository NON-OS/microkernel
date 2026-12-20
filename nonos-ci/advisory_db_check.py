#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""cargo-deny keeps its advisory database apart from the one of cargo-audit.

The supply-chain job runs both. Each clones RustSec into a directory of its
own layout, and each refuses a non-empty directory it did not make, so when
deny.toml pointed cargo-deny at ~/.cargo/advisory-db, the default of
cargo-audit, whichever ran second on a machine failed its scan. This reads
[advisories] db-path from deny.toml and fails if it names that directory.

    nonos-ci/advisory_db_check.py [deny.toml]
    nonos-ci/advisory_db_check.py --self-test
"""
import os
import sys
import tomllib

# cargo-audit's database when no --db is given, as cargo-deny expands a path.
AUDIT = ("~/.cargo/advisory-db", "$CARGO_HOME/advisory-db")


def shared(db_path):
    """True when a deny.toml db-path is the directory cargo-audit uses."""
    norm = os.path.normpath(db_path.replace("${CARGO_HOME}", "$CARGO_HOME"))
    return norm in AUDIT


def check(text):
    """The db-path of deny.toml text that cargo-audit also uses, or None."""
    db = tomllib.loads(text).get("advisories", {}).get("db-path")
    return db if db is not None and shared(db) else None


def self_test():
    assert check('[advisories]\ndb-path = "~/.cargo/advisory-db"\n') == "~/.cargo/advisory-db"
    assert check('[advisories]\ndb-path = "~/.cargo/advisory-db/"\n')
    assert check('[advisories]\ndb-path = "${CARGO_HOME}/advisory-db"\n')
    assert check('[advisories]\ndb-path = "$CARGO_HOME/advisory-dbs"\n') is None
    assert check('[advisories]\nyanked = "deny"\n') is None
    print("advisory-db: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = argv[1] if len(argv) > 1 else "deny.toml"
    with open(path, encoding="utf-8") as f:
        db = check(f.read())
    if db:
        print(f"advisory-db: {path} points cargo-deny at {db}, the database of cargo-audit")
        return 1
    print(f"ok {path} keeps the cargo-deny advisory database apart from cargo-audit")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
