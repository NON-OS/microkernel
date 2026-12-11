# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test only: the keys an enrolment admitted, set by the test, as
        NoxEnrolment answers admitted(leaf) to the bond. Never deployed.
"""

admitted: public(HashMap[bytes32, bool])


@external
def admit(leaf: bytes32):
    self.admitted[leaf] = True
